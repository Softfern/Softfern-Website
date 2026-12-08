import Image from "next/image";
import Link from "next/link";

import { AppCard } from "@/components/app-card";
import { GitHubIcon, Icon, type IconName } from "@/components/icons/icon";
import { SectionHeading } from "@/components/page-header";
import { ReleaseItem } from "@/components/release-item";
import { ApiUnavailable, EmptyState } from "@/components/states";
import { Button } from "@/components/ui/button";
import { getApps, getReleases, getSiteConfig, settle } from "@/lib/api";
import { totalDownloads } from "@/lib/format";
import { pageMetadata } from "@/lib/metadata";
import { siteConfig } from "@/lib/site";

export const dynamic = "force-dynamic";
export const metadata = pageMetadata({ path: "/" });

const principles: { icon: IconName; title: string; text: string }[] = [
  {
    icon: "code",
    title: "Open source",
    text: "Every application is developed in the open on GitHub and released under the MIT License. Anyone can inspect, use and improve it.",
  },
  {
    icon: "leaf-01",
    title: "Simple by design",
    text: "Focused tools that do one job well. No accounts, telemetry, advertising or subscriptions, and nothing to configure before you start.",
  },
  {
    icon: "chart-line-data-01",
    title: "Built for performance",
    text: "Native Rust applications built with Iced. No Electron, WebView or browser engine, so they start quickly and stay light.",
  },
  {
    icon: "shield-01",
    title: "Reliable software",
    text: "Local-first storage, atomic writes and recoverable configuration. Tested on Windows, Linux and macOS before every release.",
  },
  {
    icon: "user-multiple",
    title: "Community-driven",
    text: "Bug reports, ideas and pull requests shape what we build next. Development happens in public issues and discussions.",
  },
];

export default async function HomePage() {
  const [apps, releases, config] = await Promise.all([settle(getApps()), settle(getReleases(1, 5)), settle(getSiteConfig())]);
  const announcement = config.ok ? config.data.announcement : null;

  return (
    <>
      {announcement && (
        <div className="border-b border-border bg-accent-subtle">
          <p className="container-page py-2 text-center text-label text-text">
            {announcement.href ? (
              <Link href={announcement.href} className="font-medium hover:underline">
                {announcement.message}
              </Link>
            ) : (
              announcement.message
            )}
          </p>
        </div>
      )}

      {/* Hero */}
      <section className="border-b border-border">
        <div className="container-page grid items-center gap-12 py-16 md:py-24 lg:grid-cols-[1fr_1.1fr]">
          <div>
            <p className="eyebrow">Open-source software from Softfern</p>
            <h1 className="mt-3 text-[2.5rem] leading-[1.08] font-semibold tracking-[-0.025em] text-text sm:text-[3.25rem]">
              {siteConfig.slogan}
            </h1>
            <p className="mt-5 max-w-xl text-[1.125rem] leading-relaxed text-text-secondary">{siteConfig.description}</p>
            <div className="mt-8 flex flex-wrap gap-3">
              <Button asChild variant="primary" size="lg">
                <Link href="/apps">
                  Explore applications
                  <Icon name="arrow-right-01" size="sm" />
                </Link>
              </Button>
              <Button asChild size="lg">
                <Link href="/downloads">
                  <Icon name="download-01" size="sm" />
                  Browse downloads
                </Link>
              </Button>
            </div>
            <a
              href={siteConfig.github.url}
              target="_blank"
              rel="noopener noreferrer"
              className="mt-6 inline-flex items-center gap-2 text-label font-medium text-text-secondary hover:text-text"
            >
              <GitHubIcon size={16} />
              View the GitHub organization
              <Icon name="arrow-up-right-01" size="xs" />
            </a>
          </div>

          <figure className="relative">
            <div className="overflow-hidden rounded-xl border border-border bg-surface shadow-elevated">
              <Image
                src="/apps/softfern-notes/screenshots/main-light.png"
                alt="Softfern Notes showing the sidebar, notes list and Markdown editor."
                width={1176}
                height={799}
                priority
                sizes="(min-width: 1024px) 560px, 100vw"
                className="block h-auto w-full dark:hidden"
              />
              <Image
                src="/apps/softfern-notes/screenshots/main-dark.png"
                alt="Softfern Notes in the dark theme."
                width={1176}
                height={799}
                priority
                sizes="(min-width: 1024px) 560px, 100vw"
                className="hidden h-auto w-full dark:block"
              />
            </div>
            <figcaption className="mt-3 text-caption text-text-muted">
              Softfern Notes, captured from the release build. Built with Softfern Core.
            </figcaption>
          </figure>
        </div>
      </section>

      {/* Applications */}
      <section className="container-page py-16 md:py-20" aria-labelledby="apps-heading">
        <div id="apps-heading">
          <SectionHeading
            title="Applications"
            description="Native, private and free. Built on the shared Softfern Core design system."
            action={
              <Link href="/apps" className="inline-flex items-center gap-1 text-label font-medium text-accent hover:underline">
                All applications
                <Icon name="arrow-right-01" size="xs" />
              </Link>
            }
          />
        </div>
        {!apps.ok ? (
          <ApiUnavailable what="Applications" />
        ) : apps.data.length === 0 ? (
          <EmptyState title="No applications yet">Applications will appear here once they are published.</EmptyState>
        ) : (
          <div className="grid gap-5 md:grid-cols-2 lg:grid-cols-3">
            {apps.data.map((app) => (
              <AppCard key={app.slug} app={app} />
            ))}
          </div>
        )}
      </section>

      {/* Principles */}
      <section className="border-y border-border bg-background-subtle" aria-labelledby="principles-heading">
        <div className="container-page py-16 md:py-20">
          <div className="max-w-2xl">
            <h2 id="principles-heading" className="text-heading font-semibold tracking-tight text-text">
              Why Softfern?
            </h2>
            <p className="mt-2 text-text-secondary">Good software does not have to be heavy. These principles guide every project.</p>
          </div>
          <dl className="mt-10 grid gap-x-10 gap-y-8 sm:grid-cols-2 lg:grid-cols-3">
            {principles.map((p) => (
              <div key={p.title} className="border-t border-border-strong pt-5">
                <dt className="flex items-center gap-2.5 font-semibold text-text">
                  <Icon name={p.icon} size="md" className="text-accent" />
                  {p.title}
                </dt>
                <dd className="mt-2 text-text-secondary">{p.text}</dd>
              </div>
            ))}
          </dl>
        </div>
      </section>

      {/* Latest releases */}
      <section className="container-page py-16 md:py-20" aria-labelledby="releases-heading">
        <div id="releases-heading">
          <SectionHeading
            title="Latest releases"
            description="Published on GitHub Releases, with checksums for every package."
            action={
              <Link href="/releases" className="inline-flex items-center gap-1 text-label font-medium text-accent hover:underline">
                All releases
                <Icon name="arrow-right-01" size="xs" />
              </Link>
            }
          />
        </div>
        {!releases.ok ? (
          <ApiUnavailable what="Releases" />
        ) : releases.data.data.length === 0 ? (
          <EmptyState icon="tag-01" title="No releases published yet">
            Releases appear here as soon as they are published on GitHub.
          </EmptyState>
        ) : (
          <div className="divide-y divide-border border-y border-border">
            {releases.data.data.map((release) => (
              <ReleaseItem key={`${release.app_slug}-${release.tag}`} release={release} downloads={totalDownloads(release.assets)} />
            ))}
          </div>
        )}
      </section>

      {/* Contribute */}
      <section className="container-page" aria-labelledby="contribute-heading">
        <div className="surface-panel flex flex-col gap-6 p-8 md:flex-row md:items-center md:justify-between md:p-10">
          <div className="max-w-xl">
            <h2 id="contribute-heading" className="text-title font-semibold text-text">
              Help build simple software
            </h2>
            <p className="mt-2 text-text-secondary">
              Report a bug, suggest an improvement or send a pull request. Every Softfern project welcomes contributions.
            </p>
          </div>
          <div className="flex flex-wrap gap-3">
            <Button asChild>
              <Link href="/docs/development/contributing">Contributing guide</Link>
            </Button>
            <Button asChild variant="ghost">
              <a href={siteConfig.github.url} target="_blank" rel="noopener noreferrer">
                <GitHubIcon size={16} />
                GitHub
              </a>
            </Button>
          </div>
        </div>
      </section>
    </>
  );
}
