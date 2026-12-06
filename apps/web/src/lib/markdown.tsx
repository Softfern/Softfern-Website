import "server-only";

import rehypeShiki, { type RehypeShikiOptions } from "@shikijs/rehype";
import type { Element, Root } from "hast";
import { toJsxRuntime, type Components } from "hast-util-to-jsx-runtime";
import { toString } from "hast-util-to-string";
import Link from "next/link";
import type { ComponentProps, ReactNode } from "react";
import { Fragment, jsx, jsxs } from "react/jsx-runtime";
import rehypeSanitize, { defaultSchema, type Options as SanitizeSchema } from "rehype-sanitize";
import rehypeSlug from "rehype-slug";
import remarkGfm from "remark-gfm";
import remarkParse from "remark-parse";
import remarkRehype from "remark-rehype";
import { unified } from "unified";

import { CodeBlock } from "@/components/code-block";

export interface TocItem {
  id: string;
  text: string;
  depth: 2 | 3;
}

export interface RenderOptions {
  /**
   * Untrusted content (GitHub release notes) is sanitized and cannot load
   * remote images. Documentation in this repository is trusted.
   */
  trusted: boolean;
  /** Base URL for resolving relative links, e.g. a repository blob URL. */
  linkBase?: string;
}

const LANGUAGES: RehypeShikiOptions["langs"] = [
  "bash",
  "shell",
  "powershell",
  "toml",
  "json",
  "jsonc",
  "rust",
  "typescript",
  "tsx",
  "javascript",
  "yaml",
  "dockerfile",
  "sql",
  "ini",
  "diff",
  "http",
];

const SHIKI_OPTIONS: RehypeShikiOptions = {
  themes: { light: "github-light", dark: "github-dark" },
  defaultColor: false,
  langs: LANGUAGES,
  fallbackLanguage: "text",
  defaultLanguage: "text",
};

// Raw HTML is never rendered (remark-rehype drops it); sanitization is a
// second layer for untrusted Markdown.
const sanitizeSchema: SanitizeSchema = {
  ...defaultSchema,
  clobberPrefix: "",
  attributes: {
    ...defaultSchema.attributes,
    code: [...(defaultSchema.attributes?.code ?? []), ["className", /^language-[\w-]+$/]],
  },
};

function resolveHref(href: string | undefined, linkBase?: string): string | undefined {
  if (!href) return href;
  if (/^(https?:|mailto:|#|\/)/i.test(href)) return href;
  if (/^[a-z][a-z0-9+.-]*:/i.test(href)) return undefined; // javascript:, data:, etc.
  return linkBase ? new URL(href, linkBase).toString() : href;
}

function components(options: RenderOptions): Partial<Components> {
  return {
    pre: (props: ComponentProps<"pre">) => <CodeBlock {...props} />,
    a: ({ href, children, ...rest }: ComponentProps<"a">) => {
      const resolved = resolveHref(href, options.linkBase);
      if (!resolved) return <span>{children}</span>;
      if (resolved.startsWith("/") && !resolved.startsWith("//")) {
        return (
          <Link href={resolved} {...rest}>
            {children}
          </Link>
        );
      }
      if (resolved.startsWith("#")) {
        return (
          <a href={resolved} {...rest}>
            {children}
          </a>
        );
      }
      return (
        <a href={resolved} target="_blank" rel="noopener noreferrer" {...rest}>
          {children}
        </a>
      );
    },
    img: ({ src, alt }: ComponentProps<"img">) => {
      if (!options.trusted || typeof src !== "string" || !src.startsWith("/")) {
        // Remote images are blocked by the content security policy; link instead.
        const href = typeof src === "string" ? resolveHref(src, options.linkBase) : undefined;
        return href ? (
          <a href={href} target="_blank" rel="noopener noreferrer">
            {alt || "Image"}
          </a>
        ) : null;
      }
      // eslint-disable-next-line @next/next/no-img-element -- Markdown images have unknown dimensions.
      return <img src={src} alt={alt ?? ""} loading="lazy" decoding="async" />;
    },
    h2: ({ id, children }: ComponentProps<"h2">) => (
      <h2 id={id}>
        <a href={`#${id}`} className="heading-anchor">
          {children}
        </a>
      </h2>
    ),
    h3: ({ id, children }: ComponentProps<"h3">) => (
      <h3 id={id}>
        <a href={`#${id}`} className="heading-anchor">
          {children}
        </a>
      </h3>
    ),
  };
}

function extractToc(tree: Root): TocItem[] {
  const toc: TocItem[] = [];
  const visit = (node: Root | Element) => {
    for (const child of node.children) {
      if (child.type !== "element") continue;
      if ((child.tagName === "h2" || child.tagName === "h3") && typeof child.properties?.id === "string") {
        toc.push({ id: child.properties.id, text: toString(child), depth: child.tagName === "h2" ? 2 : 3 });
      } else {
        visit(child);
      }
    }
  };
  visit(tree);
  return toc;
}

/** Renders Markdown to React elements and returns its table of contents. */
export async function renderMarkdown(source: string, options: RenderOptions): Promise<{ content: ReactNode; toc: TocItem[] }> {
  const processor = unified().use(remarkParse).use(remarkGfm).use(remarkRehype);
  if (!options.trusted) processor.use(rehypeSanitize, sanitizeSchema);
  processor.use(rehypeSlug).use(rehypeShiki, SHIKI_OPTIONS);

  const tree = (await processor.run(processor.parse(source))) as Root;
  const toc = extractToc(tree);
  const content = toJsxRuntime(tree, { Fragment, jsx, jsxs, components: components(options) });
  return { content, toc };
}
