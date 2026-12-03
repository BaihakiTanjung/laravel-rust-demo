# laravel-rust-demo

Dua service dalam satu repo, masing-masing punya Dockerfile sendiri:

| Component | Stack | Port | Endpoint |
|---|---|---|---|
| `laravel/` | PHP 8.4 / Laravel 13 | 8000 | `/` |
| `rust/` | Rust 1.100 / axum 0.7 | 8080 | `/`, `/healthz` |

## Pipeline (`.github/workflows/ci-cd.yml`)

```
push main
  ├─ job test      : php artisan smoke + cargo test   (gate)
  ├─ job build     : buildx → ghcr.io/baihakitanjung/{laravel,rust}:v0.1.<sha>
  ├─ job manifest  : sed image tag di BaihakiTanjung/k3s-manifest → commit → push
  └─ job verify    : poll https://*-demo.103.77.78.114.sslip.io → harus 200
```

Tag tunggal & seragam: **`v0.1.<full-sha>`**. Job `manifest` no-op kalau tag sama (idempotent).

## Secrets yang dibutuhkan

| Secret | Isi |
|---|---|
| `MANIFEST_TOKEN` | PAT `repo` scope, akses tulis ke `BaihakiTanjung/k3s-manifest` |
| `GITHUB_TOKEN` | otomatis (dipakai push GHCR via `packages: write`) |

## Deploy manual (tanpa Actions)

```bash
docker build -t ghcr.io/baihakitanjung/laravel:v0.1.$(git rev-parse HEAD) laravel/
docker build -t ghcr.io/baihakitanjung/rust:v0.1.$(git rev-parse HEAD) rust/
docker push ghcr.io/baihakitanjung/laravel:v0.1.$(git rev-parse HEAD)
docker push ghcr.io/baihakitanjung/rust:v0.1.$(git rev-parse HEAD)
```

## Live

- https://laravel-demo.103.77.78.114.sslip.io/
- https://rust-demo.103.77.78.114.sslip.io/healthz
