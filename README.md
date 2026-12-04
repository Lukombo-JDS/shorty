# Shortener url CLI

A cli that create a smaller url masked version of the source url.
Easy to use into the terminal: 
- enter the url -> get a short masked version of it.
- enter the short masked url -> get the source url

## Objectives

Learned the basic of Rust through a small CLI project:

- testing
- struct
- borrowing
- ownership
- Error handling
- terminal interaction

## Stack

- Rust std for the most part.

## Build & release

```
cargo build --release
cp ./target/release/shorty ./shorty
```

## Usage

```shell
shorty -c <url> : create the url key into store.json
shorty -g <url_key> : get the url source
shorty -l -n <number> : list n element of the json file
```