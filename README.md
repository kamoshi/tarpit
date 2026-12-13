# Archive Tarpit

Archive Tarpit is a small Rust/Axum defensive honeypot interface. It presents a fictional technical archive and streams synthetic words over Server-Sent Events. It never mines cryptocurrency, runs hidden browser workloads, or exposes real data. Use it only on a controlled host or behind a trusted reverse proxy.

## License

Licensed under the GNU Affero General Public License, version 3 or later (AGPL-3.0-or-later).

## Quick start

```sh
cargo run
# open http://127.0.0.1:8080/archive
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
nix develop
nix build
nix run
nix flake check
```

The Nix flake pins nixpkgs and supports `x86_64-linux` and `aarch64-linux`. The NixOS module is exposed as `nixosModules.default`.

## Architecture and API

Axum routes requests, `generator.rs` trains a Markov chain from the attributed `corpus/` excerpts and creates archive records, `stream.rs` owns one bounded SSE channel per admitted client, and `limits.rs` enforces global/per-IP concurrency plus request rate limits. The browser uses native `EventSource` and `textContent` only.

* `GET /` redirects to `/archive`.
* `GET /archive` serves the terminal interface.
* `GET /api/archive/start` returns synthetic metadata JSON.
* `GET /api/data_stream/:token` returns SSE events: `start`, `word`, `newline`, `progress`, `links`, and `done`.
* `GET /health` returns `ok`.

## Configuration

`BIND_ADDRESS` defaults to `127.0.0.1:8080`; `MAX_CONNECTIONS=32`; `MAX_CONNECTIONS_PER_IP=4`; `MAX_STREAM_DURATION_SECS=120`; `MAX_WORDS_PER_STREAM=500`; `WORD_DELAY_MS=25`; `MAX_LINKS_PER_STREAM=10`; `STREAMING_ENABLED=true`; and `REQUEST_RATE_LIMIT=30` with `REQUEST_RATE_WINDOW_SECS=60`. Invalid values are rejected at startup. IPs are held only in memory for active rate limiting and are not logged persistently; logs contain a short-lived operational IP field for rejection/start diagnostics.

Logging uses [`tracing`](https://tracing.rs/) with `tracing-subscriber`. JSON logs are the default; set `LOG_FORMAT=pretty` for local terminal output. `RUST_LOG` controls filtering, for example `RUST_LOG=archive_tarpit=debug,tower_http=info`.

## NixOS

```nix
{ inputs, ... }: {
  imports = [ inputs.archive-tarpit.nixosModules.default ];
  nixpkgs.overlays = [(final: prev: { archive-tarpit = inputs.archive-tarpit.packages.${final.system}.default; })];
  services.archive-tarpit.enable = true;
}
```

The service runs as an unprivileged user, binds localhost by default, and has systemd hardening, CPU, and memory limits. Put it behind a reverse proxy rather than exposing it directly.

## Nginx / Anubis compatibility

```nginx
limit_req_zone $binary_remote_addr zone=archive:10m rate=2r/s;
location / {
  limit_req zone=archive burst=4 nodelay;
  proxy_pass http://127.0.0.1:8080;
  proxy_buffering off;
  proxy_cache off;
  proxy_read_timeout 130s;
  proxy_set_header Host $host;
  proxy_set_header X-Real-IP $remote_addr;
  # Only set X-Forwarded-For when this proxy is the trusted boundary.
  proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
}
```

An existing Anubis deployment can proxy this service normally. Do not bypass its policy or trust forwarded headers from untrusted clients.

## Security and limitations

All archive identifiers, timestamps, links, checksums, and records are fabricated. Stream prose is generated from short, attributed Wikipedia-derived computer-science excerpts; see `corpus/README.md`. There are no downloads or arbitrary external links. Streams stop on disconnect, after conservative word/time limits, or when capacity is exhausted; rejected clients receive 429/503. For production, add host-level firewalling, TLS at the proxy, and monitoring of system resource usage.

## Interface preview

```text
GLADE ART DATA ARCHIVE       ● STREAMING
Archive ID: ARC-7F2A91       Record count: 7,001,968+
BEGIN TRANSMISSION //
The replication node reported an incomplete metadata sequence.
[13:20:40] archive_fragment_001.dat (128 KB)
```
