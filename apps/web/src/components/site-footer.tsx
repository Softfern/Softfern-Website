import Link from "next/link";

import { GitHubIcon } from "@/components/icons/icon";
import { Logo } from "@/components/logo";
import { siteConfig } from "@/lib/site";

const sections = [
  {
    title: "Website",
    links: [
      { title: "Applications", href: "/apps" },
      { title: "Downloads", href: "/downloads" },
      { title: "Releases", href: "/releases" },
    ],
  },
  {
    title: "Documentation",
    links: [
      { title: "Introduction", href: "/docs/getting-started/introduction" },
      { title: "Installation", href: "/docs/getting-started/installation" },
      { title: "Contributing", href: "/docs/development/contributing" },
      { title: "API", href: "/docs/api/overview" },
    ],
  },
  {
    title: "Open source",
    links: [
      { title: "GitHub organization", href: siteConfig.github.url, external: true },
      { title: "Website source", href: siteConfig.github.website, external: true },
      { title: "Softfern Core", href: "https://github.com/Softfern/Softfern-Core", external: true },
    ],
  },
];

export function SiteFooter() {
  const year = new Date().getFullYear();
  return (
    <footer className="mt-24 border-t border-border bg-background-subtle">
      <div className="container-page grid gap-10 py-12 md:grid-cols-[1.4fr_repeat(3,1fr)]">
        <div className="max-w-xs">
          <Logo />
          <p className="mt-3 text-label text-text-secondary">{siteConfig.slogan}</p>
          <a
            href={siteConfig.github.url}
            target="_blank"
            rel="noopener noreferrer"
            className="mt-4 inline-flex items-center gap-2 text-label text-text-secondary hover:text-text"
          >
            <GitHubIcon size={16} />
            github.com/Softfern
          </a>
        </div>
        {sections.map((section) => (
          <div key={section.title}>
            <h2 className="text-label font-semibold text-text">{section.title}</h2>
            <ul className="mt-3 space-y-2">
              {section.links.map((link) => (
                <li key={link.href}>
                  {"external" in link ? (
                    <a href={link.href} target="_blank" rel="noopener noreferrer" className="text-label text-text-secondary hover:text-text">
                      {link.title}
                    </a>
                  ) : (
                    <Link href={link.href} className="text-label text-text-secondary hover:text-text">
                      {link.title}
                    </Link>
                  )}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <div className="border-t border-border">
        <div className="container-page flex flex-col gap-2 py-6 text-caption text-text-muted sm:flex-row sm:items-center sm:justify-between">
          <p>© {year} Softfern. Softfern software is open source and released under the MIT License where applicable.</p>
          <p>
            Icons by{" "}
            <a href="https://hugeicons.com" target="_blank" rel="noopener noreferrer" className="underline-offset-2 hover:underline">
              Hugeicons
            </a>{" "}
            (MIT).
          </p>
        </div>
      </div>
    </footer>
  );
}
