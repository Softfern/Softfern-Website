import { AppCard } from "@/components/app-card";
import { PageHeader } from "@/components/page-header";
import { ApiUnavailable, EmptyState } from "@/components/states";
import { getApps, settle } from "@/lib/api";
import { pageMetadata } from "@/lib/metadata";

export const dynamic = "force-dynamic";
export const metadata = pageMetadata({
  title: "Applications",
  description: "Softfern applications and libraries: native, private, open-source software for Windows, Linux and macOS.",
  path: "/apps",
});

export default async function AppsPage() {
  const apps = await settle(getApps());
  const applications = apps.ok ? apps.data.filter((a) => a.kind === "application") : [];
  const libraries = apps.ok ? apps.data.filter((a) => a.kind === "library") : [];

  return (
    <>
      <PageHeader
        eyebrow="Applications"
        title="Softfern applications"
        description="Native desktop software written in Rust. Every application works offline, keeps your data on your computer and is free to use, study and modify."
      />
      <div className="container-page space-y-16 py-12">
        {!apps.ok ? (
          <ApiUnavailable what="Applications" />
        ) : apps.data.length === 0 ? (
          <EmptyState title="No applications yet">Applications will appear here once they are published.</EmptyState>
        ) : (
          <>
            {applications.length > 0 && (
              <section aria-labelledby="desktop-apps">
                <h2 id="desktop-apps" className="mb-6 text-heading font-semibold tracking-tight text-text">
                  Desktop applications
                </h2>
                <div className="grid gap-5 md:grid-cols-2">
                  {applications.map((app) => (
                    <AppCard key={app.slug} app={app} showFeatures />
                  ))}
                </div>
              </section>
            )}
            {libraries.length > 0 && (
              <section aria-labelledby="libraries">
                <h2 id="libraries" className="text-heading font-semibold tracking-tight text-text">
                  Libraries
                </h2>
                <p className="mt-1 mb-6 text-text-secondary">The shared foundation Softfern applications are built on.</p>
                <div className="grid gap-5 md:grid-cols-2">
                  {libraries.map((app) => (
                    <AppCard key={app.slug} app={app} showFeatures />
                  ))}
                </div>
              </section>
            )}
          </>
        )}
      </div>
    </>
  );
}
