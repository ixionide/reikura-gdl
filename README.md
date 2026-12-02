# reikura-gdl

reikura-gdl is an attempt at reimplementation of ikura-gdl engine. An old visual novel engine mostly used by D.O.

## Status

It's very much a work in progress, there is still a lot of work that needs to be done for it to be functional. Currently it can run Crescendo up to the title screen the same way the original engine does putting aside the movie playback

## Motivation

This project started out as a learning exercise in reverse engineering. Since learning was the initial purpose, all of the reverse engineering and code was done manually from scratch.

## Tools

This repo also includes tools to work with the engine's file formats:

- Scenario (`.isf`) assembler & disassembler
- Archive packer & unpacker

You can build them with:
```sh
cargo build --release --package tools
```
