# amazonstore-cli

Search [Amazon.de](https://www.amazon.de/) products and prices from the command line. Designed for AI agents and humans.

No API key or authentication required. All prices in EUR.

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/SeverinAlexB/amazonstore-cli/master/install.sh | sh
```

Downloads the latest binary to `/usr/local/bin`. Run again to update.

### Build from source

Requires [Rust](https://rustup.rs/) 1.85+.

```bash
git clone https://github.com/SeverinAlexB/amazonstore-cli.git
cd amazonstore-cli
cargo install --path .
```

## Usage

```
amazonstore-cli <command> [options]
```

### Search products

```bash
amazonstore-cli search "laptop"
amazonstore-cli search "kaffeemaschine" --limit 10
amazonstore-cli search "kopfhörer" --sort price-asc
amazonstore-cli search "raspberry pi" --sort rating --limit 5
```

| Flag | Description | Default |
|------|-------------|---------|
| `--limit <n>` | Max results (1-100) | 20 |
| `--sort <method>` | `relevance`, `price-asc`, `price-desc`, `rating`, `newest` | relevance |

Example output:

```
## Amazon.de: "raspberry pi" (showing 5 of 5000)

### 1. Raspberry Pi 5 4GB
- **Price:** €87.26
- **Rating:** 4.8/5 (1465 reviews)
- **ASIN:** B0CK3L9WD3
- **URL:** https://www.amazon.de/dp/B0CK3L9WD3
```

### Get product details

```bash
amazonstore-cli product B0CK3L9WD3
amazonstore-cli product "https://www.amazon.de/dp/B0CK3L9WD3"
amazonstore-cli product B0CK3L9WD3 --section specifications
amazonstore-cli product B0CK3L9WD3 --section features
```

Accepts 10-character ASINs or full amazon.de URLs.

| Flag | Description | Default |
|------|-------------|---------|
| `--section <name>` | `overview`, `description`, `features`, `specifications` | all |

### Global flags

| Flag | Description | Default |
|------|-------------|---------|
| `--no-cache` | Bypass local cache | false |
| `--json` | Output raw JSON | false |
| `--debug` | Verbose logging to stderr | false |

## Caching

Results are cached locally to reduce requests:

- **Search:** 1 hour
- **Product:** 24 hours

Cache location: `~/Library/Caches/amazonstore-cli/` (macOS) or `~/.cache/amazonstore-cli/` (Linux).

Cached results show a "Data from" timestamp. Use `--no-cache` to bypass.

## How it works

amazonstore-cli fetches Amazon.de pages using HTTP requests with browser TLS fingerprinting (via [rquest](https://github.com/nickel-org/rquest)) and extracts product data from the HTML using CSS selectors.

Cross-process rate limiting (via file locking) ensures safe parallel usage by AI agents.

## Claude Code Skill

This project includes a Claude Code skill for AI agent integration.

```
/install-plugin amazon-agent@SeverinAlexB/amazonstore-cli
```

The agent can then answer questions like:

- *"Find me the cheapest laptop on Amazon.de"*
- *"What are the specs for this Raspberry Pi?"*
- *"Compare Bluetooth headphones by rating"*
- *"What's the price of this product?"*

Requires the `amazonstore-cli` binary on your PATH.

## License

MIT
