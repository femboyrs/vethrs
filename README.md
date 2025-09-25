# vethrs

## Overview

`vethrs` generates Ethereum addresses that start with a user-defined hexadecimal prefix.  
It uses multi-threading (Rayon) for fast parallel searching and prints progress logs while running.

## Installation

Clone the repository and build in release mode:

```bash
git clone https://github.com/femboyrs/vethrs.git
cd vethrs

cargo build --release

The binary will be located at: `target/release/vethrs`
```

## Usage
1. `./target/release/vethrs <prefix, eg: 1111>` (This will search for an Ethereum address beginning with)

## avg Attempts per Prefix L.

```
4 hex characters: ~65k attempts

5 hex characters: ~1M attempts

6 hex characters: ~16M attempts
```