<p align="center">
  <img src="port/assets/icon.png" alt="" width="128" height="128">
</p>

<h1 align="center">ancode</h1>

<p align="center">
  Visual Studio Code, rebuilt in Rust — with an Android port in progress.
</p>

<p align="center">
  <a href="https://github.com/duskine/ancode/releases/latest"><b>Download</b></a>
  &nbsp;·&nbsp;
  <a href="#benchmark">Benchmark</a>
  &nbsp;·&nbsp;
  <a href="#coverage">Coverage</a>
  &nbsp;·&nbsp;
  <a href="#build">Build</a>
</p>

![ancode with the VS Code source open, dark theme](port/assets/screenshot.png)

VS Code 1.150.0 runs on your desktop as a native Rust app — not Electron. The workbench, editor and services are Rust on [GPUI](https://www.gpui.rs); extensions run unchanged in VS Code's own extension host on Bun. The goal is the same look, keyboard, mouse, settings and extension API, checked part by part against upstream.

This repo is a fork of [RSCode](https://github.com/rokartur/rscode) that adds Android as a target. Desktop builds for macOS, Linux and Windows are inherited from upstream. **Android support is not finished yet** — the GPUI mobile layer is wired in, but the extension host on Android still needs validation (see [Limitations](#limitations)).

Extensions come from Open VSX. More VS Code galleries can be added as stores.