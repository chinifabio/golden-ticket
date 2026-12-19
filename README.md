# Ticket

Small Rust (`axum` + `turso`) web app for running a single-winner scratch-off ticket draw over WhatsApp. An admin adds or prefills phone contacts, enables/disables who participates, generates `N` tickets (only one wins) with unguessable URLs, sends each link via `wa.me`, and tracks which tickets have been sent and scratched. Long-press a contact row to delete it. The UI follows the request `Accept-Language` header (Italian and English, falling back to Italian).

## Setup

### Docker Compose + Tailscale Funnel

1. Copy the example environment and prefill files and configure them:

   ```bash
   cp .env.example .env
   cp prefill.json.example prefill.json
   ```

   Set at least `ADMIN_PASSWORD` and `TS_AUTHKEY`. Make sure Funnel is allowed for the node/tag in your Tailscale ACL policy. `prefill.json` is bind-mounted at `/config/prefill.json:ro`, so it must exist before starting Compose (use `{}` if you do not want prefilled contacts).

2. Start both services (`webserver` and the `tailscale` sidecar):

   ```bash
   docker compose up -d --build
   ```

   The app will be available at `https://<TS_HOSTNAME>.<your-tailnet>.ts.net/admin` (HTTP Basic Auth username: `admin`).

### Environment Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ADMIN_PASSWORD` | Yes | — | HTTP Basic Auth password for `/admin` (username is `admin`). |
| `TS_AUTHKEY` | Yes (Compose) | — | Tailscale auth key used by the sidecar. |
| `TS_HOSTNAME` | No | `ticket` | Tailnet hostname for the Funnel endpoint. |
| `DEFAULT_COUNTRY_CODE` | No | — | Digits-only prefix added to phone numbers without `+` or `00`. |
| `PUBLIC_ORIGIN` | No | — | Explicit `http(s)://host` origin override; leave empty to derive from proxy headers. |
| `TRUST_PROXY_HEADERS` | No | `false` (`true` in Compose) | Trust `Forwarded`, `X-Forwarded-Proto`, and `X-Forwarded-Host` headers. |
| `PREFILL_PATH` | No | — (`/config/prefill.json` in Compose) | Path to a `prefill.json` file imported on startup (`INSERT OR IGNORE`). |
| `TS_USERSPACE` | No | `false` | Set to `true` if `/dev/net/tun` is not available. |
| `TS_EXTRA_ARGS` | No | — | Extra arguments passed to `tailscale up` (for example `--advertise-tags=tag:funnel`). |

### Prefill Format (`prefill.json`)

JSON object mapping contact names to phone numbers:

```json
{
  "Mario Rossi": "+39 333 123 4567",
  "Luisa Bianchi": "347 987 6543"
}
```

Entries are validated on startup (malformed JSON or invalid phone numbers abort startup) and inserted with `INSERT OR IGNORE` by normalized phone number, so existing contacts keep their enabled/ticket state across restarts.

### Local Development

```bash
ADMIN_PASSWORD=secret DEFAULT_COUNTRY_CODE=39 cargo run
```

Open `http://localhost:3000/admin` (Basic Auth username: `admin`, password: `secret`).

## Why Tailscale Funnel

The Web Contact Picker API (`navigator.contacts`) is only available in secure contexts (`https://` or `localhost`). Tailscale Funnel exposes the local webserver over public HTTPS with automatic TLS certificates, without needing to buy a domain, configure a reverse proxy, or manage certificates manually.

## iOS and the Contact Picker API

On iOS, WebKit keeps the Contact Picker API disabled by default:

1. Enable **Settings > Safari > Advanced > Feature Flags > Contact Picker API**.
2. Open the admin page in **Safari**.

Other browsers on iOS (such as Chrome or Brave) use WebKit under the hood and do not expose the Contact Picker API even when the Safari feature flag is enabled. If you cannot use Safari, use the manual contact form instead.
