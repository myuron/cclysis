default:
  @just --list

fmt:
  cargo fmt

lint:
  cargo clippy

check:
  cargo check

build:
  cargo build

test:
  cargo test

run:
  cargo run
