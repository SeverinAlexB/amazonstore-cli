---
name: amazon-agent
description: "Query Amazon.de product data using the amazonstore-cli command-line tool. Use when the user asks about Amazon products, prices, or anything related to Amazon.de — including searching for products, comparing options, checking specifications, finding prices, or reading product details. Triggers include questions like 'Find me a laptop on Amazon', 'What's the price of this product?', 'Compare headphones on Amazon.de', 'Show me the specs for this product', or 'What are the best-rated keyboards?'."
---

# Amazon Agent

Query Amazon.de product data using the `amazonstore-cli` command-line tool.

## Commands

### search

Search for products on Amazon.de.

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

### product

Get detailed product information by ASIN or URL.

```bash
amazonstore-cli product B0CK3L9WD3
amazonstore-cli product "https://www.amazon.de/dp/B0CK3L9WD3"
amazonstore-cli product B0CK3L9WD3 --section specifications
amazonstore-cli product B0CK3L9WD3 --section features
```

| Flag | Description | Default |
|------|-------------|---------|
| `--section <name>` | `overview`, `description`, `features`, `specifications` | all |

### Global flags

| Flag | Description | Default |
|------|-------------|---------|
| `--no-cache` | Bypass local cache | false |
| `--json` | Output raw JSON | false |
| `--debug` | Verbose logging to stderr | false |

## Workflows

### 1. Find and compare products

```bash
# Search for options
amazonstore-cli search "bluetooth kopfhörer" --limit 10 --sort rating

# Get details on specific products
amazonstore-cli product <ASIN1>
amazonstore-cli product <ASIN2>
```

### 2. Check product specifications

```bash
amazonstore-cli product <ASIN> --section specifications
```

### 3. Find cheapest options

```bash
amazonstore-cli search "usb c kabel" --sort price-asc --limit 10
```

### 4. Compare prices

```bash
amazonstore-cli search "raspberry pi 5" --sort price-asc --limit 10
```

### 5. Get product features

```bash
amazonstore-cli product <ASIN> --section features
```

## Tips

- ASINs from search results can be used directly with the `product` command
- Amazon.de URLs also work with the `product` command
- Use `--json` for structured data processing
- Use `--sort price-asc` to find the cheapest options
- Use `--sort rating` to find best-rated products
- All prices are in EUR
- Results are cached locally (search: 1h, product: 24h)
- Use `--no-cache` to force fresh data
- Search queries work in both German and English
