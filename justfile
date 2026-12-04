set dotenv-load
set shell := ["bash", "-euc"]

backend_dir      := "backend"
frontend_dir     := "frontend"
frontend_dist    := frontend_dir / "app/dist"
binary_name      := "green-ecolution"
valhalla_tiles_dir := ".docker/infra/valhalla/custom_files"
pbf_patch_image := env("PBF_PATCH_IMAGE", "ghcr.io/green-ecolution/streamlet/pbf-patch:latest")

app_version        := `git describe --tags --always --dirty 2>/dev/null || echo "dev"`
app_git_commit     := `git rev-parse --short HEAD 2>/dev/null || echo "unknown"`
app_git_branch     := `git rev-parse --abbrev-ref HEAD 2>/dev/null || echo "unknown"`
app_build_time     := `date -u +'%Y-%m-%dT%H:%M:%SZ'`

postgres_user     := env("POSTGRES_USER", "postgres")
postgres_password := env("POSTGRES_PASSWORD", "postgres")
postgres_db       := env("POSTGRES_DB", "postgres")
postgres_host     := env("POSTGRES_HOST", "localhost")
postgres_port     := env("POSTGRES_PORT", "5432")

export USER_ID := `echo "$(id -u):$(id -g)"`

domain   := env("DOMAIN", "green-ecolution.dev")
local_ip := `ip -4 route get 1.1.1.1 2>/dev/null | awk '{print $7; exit}' || ipconfig getifaddr en0 2>/dev/null || echo '127.0.0.1'`

porkbun_api_key        := env("PORKBUN_API_KEY", "")
porkbun_secret_api_key := env("PORKBUN_SECRET_API_KEY", "")

app_host           := if porkbun_api_key != "" { local_ip + "." + domain } else { "localhost" }
bind_addr          := if porkbun_api_key != "" { "0.0.0.0" } else { "127.0.0.1" }
traefik_config     := if porkbun_api_key != "" { "traefik.yaml" } else { "traefik-no-tls.yaml" }
traefik_entrypoint := if porkbun_api_key != "" { "websecure" } else { "web" }
app_proto          := if porkbun_api_key != "" { "https" } else { "http" }
app_port           := if porkbun_api_key != "" { "3443" } else { "3000" }

db_url := "postgres://" + postgres_user + ":" + postgres_password + "@" + postgres_host + ":" + postgres_port + "/" + postgres_db
sqlx_prepare_db := "sqlx_prepare"
sqlx_prepare_db_url := "postgres://" + postgres_user + ":" + postgres_password + "@" + postgres_host + ":" + postgres_port + "/" + sqlx_prepare_db

alias fe-dev := frontend-dev
alias fe-preview := frontend-preview

# Show available recipes
default:
    @just --list

# Install toolchains + deps, build frontend workspace packages (ui, backend-client, plugin-interface) and domain WASM
[group('setup')]
setup: build-domain-wasm
    @echo "Checking Rust toolchain..."
    @command -v cargo >/dev/null 2>&1 || { echo "cargo missing (install rustup)"; exit 1; }
    cd {{ backend_dir }} && cargo fetch --locked
    @echo "Installing frontend deps..."
    @command -v pnpm >/dev/null 2>&1 || { echo "pnpm missing (hint: corepack enable)"; exit 1; }
    cd {{ frontend_dir }} && pnpm install
    @echo "Building frontend workspace packages..."
    cd {{ frontend_dir }} && pnpm --filter=!frontend -r build
    @echo "Building Keycloak login theme..."
    @just build-keycloak-theme

# Clean build artifacts
[group('setup')]
clean:
    @echo "Cleaning..."
    cd {{ backend_dir }} && cargo clean
    rm -rf bin
    rm -rf .docker/infra/valhalla/custom_files
    rm -rf {{ frontend_dist }}

# Update Nix hashes (frontend + backend)
[group('setup')]
nix-update-hashes:
    @echo "Updating Nix hashes (frontend + backend)..."
    nix-shell -p nix-update --run "nix-update --flake --version=skip frontend"
    nix-shell -p nix-update --run "nix-update --flake --version=skip backend"

# Compile the Rust binary
_compile-backend:
    @echo "Compiling Rust binary..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo build --release --locked --bin {{ binary_name }}
    mkdir -p bin
    cp {{ backend_dir }}/target/release/{{ binary_name }} bin/{{ binary_name }}

# Build the domain WASM bindings into frontend/packages/domain-wasm/pkg
[group('build')]
build-domain-wasm:
    @echo "Building domain WASM bindings..."
    @command -v wasm-pack >/dev/null 2>&1 || { echo "wasm-pack missing (cargo install wasm-pack)"; exit 1; }
    cd {{ backend_dir }} && wasm-pack build crates/domain-wasm --target bundler --out-dir ../../../{{ frontend_dir }}/packages/domain-wasm/pkg --release

# Build frontend (pnpm)
[group('build')]
build-frontend: build-domain-wasm handbook-pdf
    @echo "Building frontend..."
    @command -v pnpm >/dev/null 2>&1 || { echo "pnpm missing"; exit 1; }
    cd {{ frontend_dir }} && pnpm install --frozen-lockfile
    cd {{ frontend_dir }} && pnpm run build
    @echo "Frontend build done."

# Render the user handbook PDF
[group('build')]
handbook-pdf:
    @echo "Rendering handbook PDF..."
    @command -v typst >/dev/null 2>&1 || { echo "typst missing (nix shell nixpkgs#typst)"; exit 1; }
    @pinned_version="$(sed -n 's/^ARG TYPST_VERSION=\(.*\)/\1/p' {{ frontend_dir }}/Dockerfile)"; \
        local_version="$(typst --version | awk '{print $2}')"; \
        if [ "$local_version" != "$pinned_version" ]; then \
            echo "warning: local typst is $local_version, but frontend/Dockerfile pins $pinned_version — the shipped PDF is rendered by the pinned version"; \
        fi
    node {{ frontend_dir }}/handbook/src/cli.mjs
    mkdir -p {{ frontend_dir }}/app/public/handbook
    typst compile \
        --root {{ frontend_dir }}/handbook \
        --font-path {{ frontend_dir }}/handbook/typst/fonts \
        --font-path {{ frontend_dir }}/app/public/fonts \
        {{ frontend_dir }}/handbook/typst/manual.typ \
        {{ frontend_dir }}/app/public/handbook/green-ecolution-handbuch.pdf
    @echo "Handbook PDF written to {{ frontend_dir }}/app/public/handbook/"

# Render the handbook PDF for a dev session, but only when it is missing:
# rendering on every start costs seconds, and a missing typst must not stop the
# dev server — the download link answers 404 until the PDF is rendered.
_handbook-pdf-if-missing:
    @if [ ! -f {{ frontend_dir }}/app/public/handbook/green-ecolution-handbuch.pdf ]; then \
        if command -v typst >/dev/null 2>&1; then \
            just handbook-pdf; \
        else \
            echo "warning: typst missing — handbook PDF download stays unavailable (just handbook-pdf)"; \
        fi; \
    fi

# Build the Rust backend
[group('build')]
build-backend: _compile-backend
    @echo "Backend build done."

# Run the Keycloak theme dev server with mocked Keycloak context
[group('build')]
keycloak-theme-dev:
    cd {{ frontend_dir }} && pnpm --filter @green-ecolution/keycloak-theme run dev

# Build the Keycloak login theme (jar + exploded theme dir)
[group('build')]
build-keycloak-theme:
    cd {{ frontend_dir }} && pnpm --filter @green-ecolution/keycloak-theme run build-keycloak-theme

# Full build: frontend + backend
[group('build')]
build: build-frontend build-keycloak-theme _compile-backend
    @echo "Build done."

# Cross-compile the backend for a target triple and copy it to bin/
_build-target triple suffix ext="":
    @echo "Building backend for {{ suffix }} ({{ triple }})..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo build --release --locked --target {{ triple }} --bin {{ binary_name }}
    mkdir -p bin
    cp {{ backend_dir }}/target/{{ triple }}/release/{{ binary_name }}{{ ext }} bin/{{ binary_name }}-{{ suffix }}{{ ext }}

# Build for all platforms
[group('build')]
build-all: build-frontend build-linux build-darwin build-windows

# Build for darwin (requires `rustup target add x86_64-apple-darwin` and a cross linker)
[group('build')]
build-darwin: (_build-target "x86_64-apple-darwin" "darwin")

# Build for linux (musl static binary; requires `rustup target add x86_64-unknown-linux-musl`)
[group('build')]
build-linux: (_build-target "x86_64-unknown-linux-musl" "linux")

# Build for windows (requires `rustup target add x86_64-pc-windows-gnu` and mingw-w64)
[group('build')]
build-windows: (_build-target "x86_64-pc-windows-gnu" "windows" ".exe")

# Run backend binary
[group('run')]
run: build
    @echo "Running backend..."
    cd {{ backend_dir }} && APP_ENVIRONMENT=local ../bin/{{ binary_name }}

# Run frontend dev server
[group('run')]
frontend-dev: _handbook-pdf-if-missing
    cd {{ frontend_dir }} && pnpm run dev

# Preview frontend build
[group('run')]
frontend-preview:
    cd {{ frontend_dir }} && pnpm run preview

# Backend + frontend dev via Traefik
[group('run')]
run-dev: _handbook-pdf-if-missing
    @command -v bacon >/dev/null 2>&1 || { echo "bacon missing — run: cargo install bacon"; exit 1; }
    @echo "Starting dev environment ({{ app_host }})..."
    @echo "  Backend:  {{ app_proto }}://{{ app_host }}:{{ app_port }}/api"
    @echo "  Frontend: {{ app_proto }}://{{ app_host }}:{{ app_port }}"
    @sed -e 's|${APP_HOST}|{{ app_host }}|g' \
        -e 's|${TRAEFIK_ENTRYPOINT}|{{ traefik_entrypoint }}|g' \
        .docker/infra/traefik/dynamic/dev-services.yaml.tmpl \
        > .docker/infra/traefik/dynamic/dev-services.yaml
    @trap 'rm -f .docker/infra/traefik/dynamic/dev-services.yaml; kill 0' EXIT; \
      ( cd {{ backend_dir }} && \
        APP_ENVIRONMENT=local \
        SQLX_OFFLINE=true \
        APP_APPLICATION__HOST=0.0.0.0 \
        APP_APPLICATION__BASE_URL={{ app_proto }}://{{ app_host }}:{{ app_port }} \
        APP_PLUGINS__PROXY__PUBLIC_URL={{ app_proto }}://plugins.{{ app_host }}:{{ app_port }} \
        APP_AUTH__ISSUER_URL={{ app_proto }}://auth.{{ app_host }}:{{ app_port }}/realms/green-ecolution \
        APP_AUTH__DEFAULT_REDIRECT_URL={{ app_proto }}://{{ app_host }}:{{ app_port }}/auth/callback \
        APP_DATABASE__HOST={{ postgres_host }} \
        APP_DATABASE__PORT={{ postgres_port }} \
        APP_DATABASE__DATABASE_NAME={{ postgres_db }} \
        APP_DATABASE__USERNAME={{ postgres_user }} \
        APP_DATABASE__PASSWORD={{ postgres_password }} \
        APP_LOG__LEVEL=debug \
        APP_LOG__FORMAT=pretty \
        bacon --headless --job run -- --bin {{ binary_name }} ) & \
      ( cd {{ frontend_dir }} && \
        USE_TRAEFIK=1 \
        VITE_BACKEND_BASEURL=/api \
        PUBLIC_DEV_URL={{ app_proto }}://{{ app_host }}:{{ app_port }} \
        pnpm run dev ) & \
      wait

# Backend + frontend locally in production mode via Traefik (release binary + prod frontend build; no devtools/debug)
[group('run')]
run-prod: build-domain-wasm _compile-backend
    @echo "Building frontend (production)..."
    cd {{ frontend_dir }} && pnpm install --frozen-lockfile
    cd {{ frontend_dir }} && VITE_BACKEND_BASEURL=/api APP_VERSION={{ app_version }} pnpm run build
    @echo "Starting prod-like environment ({{ app_host }})..."
    @echo "  App: {{ app_proto }}://{{ app_host }}:{{ app_port }}"
    @sed -e 's|${APP_HOST}|{{ app_host }}|g' \
        -e 's|${TRAEFIK_ENTRYPOINT}|{{ traefik_entrypoint }}|g' \
        .docker/infra/traefik/dynamic/dev-services.yaml.tmpl \
        > .docker/infra/traefik/dynamic/dev-services.yaml
    @trap 'rm -f .docker/infra/traefik/dynamic/dev-services.yaml; kill 0' EXIT; \
      ( cd {{ backend_dir }} && \
        APP_ENVIRONMENT=local \
        APP_APPLICATION__HOST=0.0.0.0 \
        APP_APPLICATION__BASE_URL={{ app_proto }}://{{ app_host }}:{{ app_port }} \
        APP_PLUGINS__PROXY__PUBLIC_URL={{ app_proto }}://plugins.{{ app_host }}:{{ app_port }} \
        APP_AUTH__ISSUER_URL={{ app_proto }}://auth.{{ app_host }}:{{ app_port }}/realms/green-ecolution \
        APP_AUTH__DEFAULT_REDIRECT_URL={{ app_proto }}://{{ app_host }}:{{ app_port }}/auth/callback \
        APP_DATABASE__HOST={{ postgres_host }} \
        APP_DATABASE__PORT={{ postgres_port }} \
        APP_DATABASE__DATABASE_NAME={{ postgres_db }} \
        APP_DATABASE__USERNAME={{ postgres_user }} \
        APP_DATABASE__PASSWORD={{ postgres_password }} \
        ../bin/{{ binary_name }} ) & \
      ( cd {{ frontend_dir }} && USE_TRAEFIK=1 pnpm run preview ) & \
      wait

# Build + run app + infra via Docker Compose
[group('run')]
run-docker: _acme-init _ensure-valhalla build-domain-wasm
    @echo "Running compose (infra + app)..."
    @just _compose --profile app up -d --build

# Run docker compose with the shared Traefik/Porkbun/version env
# Positional arguments keep args with spaces intact (e.g. a psql -c query).
[positional-arguments]
_compose *ARGS:
    @APP_HOST="{{ app_host }}" \
    BIND_ADDR="{{ bind_addr }}" \
    TRAEFIK_CONFIG="{{ traefik_config }}" \
    TRAEFIK_ENTRYPOINT="{{ traefik_entrypoint }}" \
    APP_PROTO="{{ app_proto }}" \
    APP_PORT="{{ app_port }}" \
    PORKBUN_API_KEY="{{ porkbun_api_key }}" \
    PORKBUN_SECRET_API_KEY="{{ porkbun_secret_api_key }}" \
    APP_VERSION="{{ app_version }}" \
    APP_GIT_COMMIT="{{ app_git_commit }}" \
    APP_GIT_BRANCH="{{ app_git_branch }}" \
    APP_BUILD_TIME="{{ app_build_time }}" \
    docker compose "$@"

# Start infrastructure services
[group('infra')]
infra-up: _acme-init _ensure-valhalla
    @test -d {{ frontend_dir }}/keycloak-theme/dist_keycloak/theme/green-ecolution \
      || echo "WARNING: keycloak theme not built - login will fall back to the default theme. Run 'just build-keycloak-theme'."
    @echo "Infra up..."
    @just _compose up -d

# Stop all compose services (infra, app and plugins)
[group('infra')]
infra-stop:
    @echo "Infra stop..."
    @COMPOSE_PROFILES='*' just _compose stop

# Stop all compose services and delete volumes
[group('infra')]
infra-down:
    @echo "Infra down (delete volumes)..."
    @COMPOSE_PROFILES='*' just _compose down -v

# Start the demo plugin used for the manual plugin integration test
[group('infra')]
plugin-demo-up:
    @just _compose --profile plugins up -d --build demo-plugin
    @echo "Demo plugin: http://localhost:5175"

# Stop and remove the demo plugin
[group('infra')]
plugin-demo-down:
    @just _compose --profile plugins rm -sf demo-plugin

# Set up ACME storage for Let's Encrypt
_acme-init:
    @if [ -n "{{ porkbun_api_key }}" ]; then \
      echo "Setting up ACME storage for Let's Encrypt..."; \
      mkdir -p .docker/infra/traefik/acme; \
      test -f .docker/infra/traefik/acme/acme.json || \
        { touch .docker/infra/traefik/acme/acme.json && chmod 600 .docker/infra/traefik/acme/acme.json; }; \
      echo "ACME storage ready."; \
    else \
      echo "No Porkbun API keys set — running without TLS."; \
    fi

# Build patched Valhalla tiles into custom_files using the streamlet pipeline
# images. Same flow as the streamlet CI, but builds locally and skips the
# S3 upload (-m), so no secrets are needed. CONSTRUCTION=1 pulls in the TBZ
# roadworks changeset, ALLOWED_PATHS=1 exports the tree positions of the
# running instance and opens footpaths around trees without road access;
# both default to off for reproducible dev tiles.
_build-valhalla-tiles:
    #!/usr/bin/env bash
    set -euo pipefail
    skip="$([[ "${CONSTRUCTION:-0}" == "1" ]] && echo false || echo true)"
    skip_paths="$([[ "${ALLOWED_PATHS:-0}" == "1" ]] && echo false || echo true)"
    work="$(mktemp -d)"
    trap 'rm -rf "$work"' EXIT
    mkdir -p "{{ valhalla_tiles_dir }}"
    points_env=()
    if [[ "$skip_paths" == "false" ]]; then
      echo "Exporting tree positions from Postgres..."
      sql="select json_build_object('type','FeatureCollection','features',coalesce(json_agg(json_build_object('type','Feature','properties',json_build_object('id',id),'geometry',json_build_object('type','Point','coordinates',json_build_array(longitude,latitude)))),'[]'::json)) from trees"
      docker compose -f compose.yaml exec -T db \
        psql -U {{ postgres_user }} -d {{ postgres_db }} -tAc "$sql" \
        > "$work/targets.geojson" \
        || { echo "error: tree export failed — is the db container running?"; exit 1; }
      [[ -s "$work/targets.geojson" ]] || { echo "error: tree export is empty"; exit 1; }
      count="$(docker compose -f compose.yaml exec -T db \
        psql -U {{ postgres_user }} -d {{ postgres_db }} -tAc 'select count(*) from trees' \
        | tr -d '[:space:]')"
      echo "Exported $count tree positions."
      points_env=(-e POINTS_FILE=/work/targets.geojson)
    fi
    echo "Building patched PBF (SKIP_CONSTRUCTION=$skip, SKIP_PATHS=$skip_paths)..."
    docker run --rm -u "$USER_ID" \
      -v "$work:/work" \
      -e DATA_DIR=/work -e OUTPUT_PATH=/work \
      -e OUTPUT_FILENAME=flensburg-updated.osm.pbf \
      -e SKIP_CONSTRUCTION="$skip" \
      -e SKIP_PATHS="$skip_paths" \
      "${points_env[@]}" \
      {{ pbf_patch_image }}
    echo "Building Valhalla tiles into {{ valhalla_tiles_dir }}..."
    docker run --rm -u "$USER_ID" \
      -v "$(pwd)/{{ valhalla_tiles_dir }}:/custom_files" \
      -v "$work:/data" \
      -e PBF_PATH=/data/flensburg-updated.osm.pbf \
      ghcr.io/green-ecolution/streamlet/generate-valhalla:latest -m
    rm -f "{{ valhalla_tiles_dir }}/flensburg-updated.osm.pbf"
    rmdir "{{ valhalla_tiles_dir }}/data" 2>/dev/null || true

# Build patched Valhalla tiles only if they are missing
_ensure-valhalla:
    #!/usr/bin/env bash
    set -euo pipefail
    if [ -f "{{ valhalla_tiles_dir }}/valhalla_tiles.tar" ]; then
      echo "Valhalla tiles present — skipping build."
    else
      just _build-valhalla-tiles
    fi

# (Re)build patched Valhalla tiles from scratch (CONSTRUCTION=1 for TBZ roadworks)
[group('infra')]
valhalla-tiles:
    #!/usr/bin/env bash
    set -euo pipefail
    echo "Removing existing Valhalla tiles..."
    # Wipe as root inside a container: the valhalla serve container may leave
    # root-owned files behind that the host user cannot delete directly.
    if [ -d "{{ valhalla_tiles_dir }}" ]; then
      docker run --rm -u 0 --entrypoint find \
        -v "$(pwd)/{{ valhalla_tiles_dir }}:/custom_files" \
        ghcr.io/green-ecolution/streamlet/generate-valhalla:latest \
        /custom_files -mindepth 1 -delete
    fi
    just _build-valhalla-tiles

# Create Porkbun DNS records for local dev
[group('infra')]
dns-setup:
    @echo "Setting up DNS records for {{ app_host }} -> {{ local_ip }}..."
    @test -n "{{ porkbun_api_key }}" || { echo "error: PORKBUN_API_KEY not set"; exit 1; }
    @test -n "{{ porkbun_secret_api_key }}" || { echo "error: PORKBUN_SECRET_API_KEY not set"; exit 1; }
    @echo "Creating A record: {{ app_host }} -> {{ local_ip }}"
    @curl -sf -X POST "https://api.porkbun.com/api/json/v3/dns/create/{{ domain }}" \
      -H "Content-Type: application/json" \
      -d '{"apikey":"{{ porkbun_api_key }}","secretapikey":"{{ porkbun_secret_api_key }}","type":"A","name":"{{ local_ip }}","content":"{{ local_ip }}","ttl":"600"}'
    @echo ""
    @echo "Creating wildcard A record: *.{{ app_host }} -> {{ local_ip }}"
    @curl -sf -X POST "https://api.porkbun.com/api/json/v3/dns/create/{{ domain }}" \
      -H "Content-Type: application/json" \
      -d '{"apikey":"{{ porkbun_api_key }}","secretapikey":"{{ porkbun_secret_api_key }}","type":"A","name":"*.{{ local_ip }}","content":"{{ local_ip }}","ttl":"600"}'
    @echo ""
    @echo "DNS records created/updated."

# Remove Porkbun DNS records
[group('infra')]
dns-cleanup:
    @echo "Removing DNS records for {{ app_host }}..."
    @test -n "{{ porkbun_api_key }}" || { echo "error: PORKBUN_API_KEY not set"; exit 1; }
    @test -n "{{ porkbun_secret_api_key }}" || { echo "error: PORKBUN_SECRET_API_KEY not set"; exit 1; }
    @curl -sf -X POST "https://api.porkbun.com/api/json/v3/dns/deleteByNameType/{{ domain }}/A/{{ local_ip }}" \
      -H "Content-Type: application/json" \
      -d '{"apikey":"{{ porkbun_api_key }}","secretapikey":"{{ porkbun_secret_api_key }}"}' || true
    @curl -sf -X POST "https://api.porkbun.com/api/json/v3/dns/deleteByNameType/{{ domain }}/A/*.{{ local_ip }}" \
      -H "Content-Type: application/json" \
      -d '{"apikey":"{{ porkbun_api_key }}","secretapikey":"{{ porkbun_secret_api_key }}"}' || true
    @echo "DNS records removed."

# Build the in-tree `migrate` binary
_migrate-build:
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo build --bin migrate

# Create a new migration file; pass a module key to create it in that module's directory (requires sqlx-cli)
[group('db')]
migrate-new name module="":
    @echo "Create new migration..."
    @command -v cargo-sqlx >/dev/null 2>&1 || { echo "sqlx-cli missing (cargo install sqlx-cli --no-default-features --features rustls,postgres)"; exit 1; }
    cd {{ backend_dir }} && cargo sqlx migrate add --source {{ if module == "" { "migrations" } else { "crates/modules/" + module + "/migrations" } }} {{ name }}

# Apply all pending migrations
[group('db')]
migrate-up: _migrate-build
    @echo "Migrating up..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate up

# Drop and recreate the database, then migrate
[group('db')]
migrate-reset: _migrate-build
    @echo "Resetting database..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate reset

# Show migration status
[group('db')]
migrate-status: _migrate-build
    @echo "Migration status..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate info

# Apply seeds on top of the current DB (assumes empty/migrated schema)
[group('db')]
seed-up: _migrate-build
    @echo "Applying seeds..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate seed

# Remove all seed data (runs *.down.sql files in reverse order)
[group('db')]
seed-down: _migrate-build
    @echo "Removing seed data..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate seed-down

# Reset DB, migrate, then apply seeds
[group('db')]
seed-reset: _migrate-build
    @echo "Resetting DB and applying seeds..."
    @cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" ./target/debug/migrate reset --with-seed

# Import the Flensburg tree cadastre into Green Ecolution (the database of `db_url`).
# Requires KATASTER_SOURCE_URL and the organization new trees belong to, e.g.
# `just import-kataster-fl --organization <uuid> --dry-run`.
[group('db')]
import-kataster-fl *ARGS:
    cd {{ backend_dir }} && DATABASE_URL="{{ db_url }}" cargo run -p irrigation-import --bin import-kataster-fl -- {{ ARGS }}

# Restore a staging pg_dump into the local DB and adapt it to the dev setup.
# Destructive: drops schema public. Pass --yes to skip the prompt.
[group('db')]
import-staging file="staging.sql" *ARGS:
    ./scripts/import-staging-dump.sh "{{ file }}" {{ ARGS }}

# Refresh sqlx offline query cache (.sqlx/) — requires running DB and sqlx-cli
[group('codegen')]
generate-sqlx: _migrate-build
    @echo "Refreshing sqlx offline cache against a clean migrated DB ({{ sqlx_prepare_db }})..."
    @command -v cargo-sqlx >/dev/null 2>&1 || { echo "sqlx-cli missing (cargo install sqlx-cli --no-default-features --features rustls,postgres)"; exit 1; }
    @-cd {{ backend_dir }} && DATABASE_URL="{{ sqlx_prepare_db_url }}" cargo sqlx database drop -y
    @cd {{ backend_dir }} && DATABASE_URL="{{ sqlx_prepare_db_url }}" cargo sqlx database create
    @cd {{ backend_dir }} && DATABASE_URL="{{ sqlx_prepare_db_url }}" ./target/debug/migrate up
    @cd {{ backend_dir }} && DATABASE_URL="{{ sqlx_prepare_db_url }}" cargo sqlx prepare --workspace -- --all-targets

# Dump the OpenAPI spec from the Rust backend into the frontend client package
[group('codegen')]
dump-openapi:
    @echo "Dumping OpenAPI spec from Rust backend..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo run --quiet --locked --bin dump-openapi > ../{{ frontend_dir }}/packages/backend-client/api-docs.json

# Run frontend code generation (refreshes api-docs.json from Rust backend, then runs pnpm generate:local)
[group('codegen')]
generate-frontend: dump-openapi
    @echo "Generating frontend..."
    @command -v pnpm >/dev/null 2>&1 || { echo "pnpm missing (hint: corepack enable)"; exit 1; }
    cd {{ frontend_dir }} && pnpm install --frozen-lockfile
    cd {{ frontend_dir }} && pnpm generate:local

# Run all backend code generation (sqlx prepare)
[group('codegen')]
generate-backend: generate-sqlx
    @echo "Backend generation done."

# Run all code generation (backend + frontend)
[group('codegen')]
generate: generate-backend generate-frontend
    @echo "All code generation done."

# Format Rust code
[group('check')]
tidy:
    @echo "cargo fmt..."
    cd {{ backend_dir }} && cargo fmt --all

# Lint Rust + frontend
[group('check')]
lint:
    @echo "cargo fmt --check + clippy + Frontend lint..."
    cd {{ backend_dir }} && cargo fmt --all -- --check
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
    cd {{ frontend_dir }} && pnpm run lint

# Build every domain crate without default features (proves portability)
[group('check')]
check-portable:
    #!/usr/bin/env bash
    set -euo pipefail
    cd {{ backend_dir }}
    for manifest in crates/domain/Cargo.toml crates/modules/*/domain/Cargo.toml; do
        cargo build --manifest-path "$manifest" --no-default-features --locked
    done

# Run Rust + frontend tests
[group('check')]
test:
    @echo "Rust tests..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo test --workspace --locked
    @echo "Frontend tests..."
    cd {{ frontend_dir }} && pnpm run test

# Run the core tests and build the core frontend without any module
[group('check')]
test-core: build-domain-wasm
    @echo "Rust core tests..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo test --locked -p domain -p module-kit -p server -p testkit
    @echo "Frontend core tests and build..."
    cd {{ frontend_dir }} && pnpm --filter=!frontend --filter=!@green-ecolution/demo-plugin -r build
    cd {{ frontend_dir }} && GE_MODULES= pnpm --filter frontend run test:run
    cd {{ frontend_dir }} && pnpm --filter frontend build:core

# Remove testcontainer leftovers; only a hard kill (SIGKILL) can leave any behind
[group('check')]
test-clean:
    #!/usr/bin/env bash
    set -euo pipefail
    ids=$(docker ps -aq --filter label=org.testcontainers.managed-by=testcontainers)
    if [ -z "$ids" ]; then echo "No testcontainer leftovers."; exit 0; fi
    echo "$ids" | xargs docker rm -f -v

# Run the domain micro-benchmarks and record measurements
[group('check')]
bench:
    @echo "Criterion benchmarks (domain, irrigation-domain)..."
    cd {{ backend_dir }} && cargo bench -p domain -p irrigation-domain --locked

# Execute every benchmark once without measuring; this is what CI runs
[group('check')]
bench-check:
    @echo "Benchmark smoke run..."
    cd {{ backend_dir }} && cargo bench -p domain -p irrigation-domain --locked -- --test

# Seed a dedicated benchmark database to one scale (xs|s|m|l)
[group('check')]
bench-db-seed scale="s" history="730":
    @test -n "${BENCH_DATABASE_URL:-}" || (echo "BENCH_DATABASE_URL is required; never point this at your dev database" >&2; exit 1)
    cd {{ backend_dir }} && cargo run --release --locked -p irrigation-tools --bin benchdb -- \
      seed --database-url "$BENCH_DATABASE_URL" --scale {{ scale }} --history-days {{ history }}

# Measure the read paths against an already seeded benchmark database
[group('check')]
bench-db-run out="target/bench/manual":
    @test -n "${BENCH_DATABASE_URL:-}" || (echo "BENCH_DATABASE_URL is required" >&2; exit 1)
    cd {{ backend_dir }} && cargo run --release --locked -p irrigation-tools --bin benchdb -- \
      run --database-url "$BENCH_DATABASE_URL" --out {{ out }}

# Grow through every scale and measure after each
[group('check')]
bench-db-campaign out="target/bench/campaign" history="730":
    @test -n "${BENCH_DATABASE_URL:-}" || (echo "BENCH_DATABASE_URL is required" >&2; exit 1)
    cd {{ backend_dir }} && cargo run --release --locked -p irrigation-tools --bin benchdb -- \
      campaign --database-url "$BENCH_DATABASE_URL" --out {{ out }} --history-days {{ history }}

# Run Rust tests with verbose output
[group('check')]
test-verbose:
    @echo "Rust tests (verbose)..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo test --workspace --locked -- --nocapture

# Build and open the Rust API docs in the browser (includes the logging field convention from telemetry.rs)
[group('check')]
docs:
    @echo "Building Rust docs..."
    cd {{ backend_dir }} && SQLX_OFFLINE=true cargo doc --workspace --no-deps --locked --open
