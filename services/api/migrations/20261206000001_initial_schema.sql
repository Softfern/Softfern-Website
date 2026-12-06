-- Softfern website: initial schema.
--
-- `applications` and `application_platforms` mirror the local catalog
-- (catalog/applications.toml) and are rewritten from it on startup.
-- `releases` and `release_assets` are a persistent cache of GitHub Releases,
-- the authoritative source; they let the API keep serving the last known
-- data when GitHub is unavailable or rate limited.
-- Documentation metadata is intentionally not stored: it is static content
-- embedded into the API binary at build time.

CREATE FUNCTION set_updated_at() RETURNS trigger AS $$
BEGIN
    NEW.updated_at = now();
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

CREATE TABLE applications (
    id               UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    slug             TEXT NOT NULL UNIQUE CHECK (slug ~ '^[a-z0-9][a-z0-9-]{0,63}$'),
    name             TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
    kind             TEXT NOT NULL CHECK (kind IN ('application', 'library')),
    status           TEXT NOT NULL CHECK (status IN ('active', 'maintenance', 'experimental', 'archived')),
    tagline          TEXT NOT NULL,
    description      TEXT NOT NULL,
    repository_owner TEXT NOT NULL,
    repository_name  TEXT NOT NULL,
    homepage         TEXT,
    license          TEXT NOT NULL,
    icon             TEXT NOT NULL,
    docs_path        TEXT,
    sync_releases    BOOLEAN NOT NULL DEFAULT TRUE,
    features         TEXT[] NOT NULL DEFAULT '{}',
    -- Display-only content from the catalog: screenshots, requirements,
    -- installation guides and registry packages.
    details          JSONB NOT NULL DEFAULT '{}'::jsonb,
    sort_order       INTEGER NOT NULL DEFAULT 0,
    created_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (repository_owner, repository_name)
);
CREATE INDEX applications_sort_idx ON applications (sort_order, name);
CREATE TRIGGER applications_updated_at BEFORE UPDATE ON applications
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE application_platforms (
    id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id  UUID NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    os              TEXT NOT NULL CHECK (os IN ('windows', 'linux', 'macos')),
    architecture    TEXT NOT NULL CHECK (architecture IN ('x86_64', 'arm64')),
    minimum_version TEXT,
    notes           TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (application_id, os, architecture)
);
CREATE INDEX application_platforms_app_idx ON application_platforms (application_id);
CREATE TRIGGER application_platforms_updated_at BEFORE UPDATE ON application_platforms
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE releases (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    application_id UUID NOT NULL REFERENCES applications (id) ON DELETE CASCADE,
    github_id      BIGINT NOT NULL UNIQUE,
    tag_name       TEXT NOT NULL,
    version        TEXT NOT NULL,
    name           TEXT,
    body           TEXT NOT NULL DEFAULT '',
    html_url       TEXT NOT NULL,
    is_prerelease  BOOLEAN NOT NULL DEFAULT FALSE,
    published_at   TIMESTAMPTZ NOT NULL,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (application_id, tag_name)
);
CREATE INDEX releases_published_idx ON releases (published_at DESC);
CREATE INDEX releases_app_published_idx ON releases (application_id, published_at DESC);
CREATE INDEX releases_app_version_idx ON releases (application_id, version);
CREATE TRIGGER releases_updated_at BEFORE UPDATE ON releases
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

CREATE TABLE release_assets (
    id             UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    release_id     UUID NOT NULL REFERENCES releases (id) ON DELETE CASCADE,
    github_id      BIGINT NOT NULL UNIQUE,
    name           TEXT NOT NULL,
    label          TEXT NOT NULL,
    os             TEXT CHECK (os IS NULL OR os IN ('windows', 'linux', 'macos')),
    architecture   TEXT CHECK (architecture IS NULL OR architecture IN ('x86_64', 'arm64')),
    kind           TEXT NOT NULL CHECK (kind IN ('installer', 'portable', 'executable', 'appimage', 'archive',
                                                 'disk_image', 'package', 'checksum', 'other')),
    size_bytes     BIGINT NOT NULL CHECK (size_bytes >= 0),
    content_type   TEXT,
    download_url   TEXT NOT NULL CHECK (download_url LIKE 'https://%'),
    sha256         TEXT CHECK (sha256 IS NULL OR sha256 ~ '^[0-9a-f]{64}$'),
    download_count BIGINT NOT NULL DEFAULT 0,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (release_id, name)
);
CREATE INDEX release_assets_release_idx ON release_assets (release_id);
CREATE TRIGGER release_assets_updated_at BEFORE UPDATE ON release_assets
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Per-application synchronisation state: the ETag enables conditional
-- requests, which GitHub does not count against the rate limit.
CREATE TABLE github_sync_state (
    application_id  UUID PRIMARY KEY REFERENCES applications (id) ON DELETE CASCADE,
    etag            TEXT,
    last_attempt_at TIMESTAMPTZ,
    last_success_at TIMESTAMPTZ,
    last_status     TEXT NOT NULL DEFAULT 'pending'
                    CHECK (last_status IN ('pending', 'ok', 'not_modified', 'not_found', 'rate_limited', 'error')),
    last_error      TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TRIGGER github_sync_state_updated_at BEFORE UPDATE ON github_sync_state
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

-- Small runtime settings that can change without a redeploy.
CREATE TABLE site_settings (
    key         TEXT PRIMARY KEY CHECK (key ~ '^[a-z][a-z0-9_.]{0,63}$'),
    value       JSONB NOT NULL,
    description TEXT,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE TRIGGER site_settings_updated_at BEFORE UPDATE ON site_settings
    FOR EACH ROW EXECUTE FUNCTION set_updated_at();

INSERT INTO site_settings (key, value, description) VALUES
    ('announcement', 'null'::jsonb,
     'Optional site-wide announcement, e.g. {"message": "Softfern Notes 0.2 is out", "href": "/releases"}. Set to null to hide.');
