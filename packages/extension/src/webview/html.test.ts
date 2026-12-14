import assert from "node:assert/strict";
import { test } from "node:test";

import { buildWebviewHtml, contentSecurityPolicy, getNonce } from "./html.js";

test("the CSP is the strict 04 §11.2 policy and carries the nonce", () => {
  const csp = contentSecurityPolicy("vscode-resource://webview", "abc123");
  assert.equal(
    csp,
    "default-src 'none'; img-src vscode-resource://webview data:; " +
      "style-src vscode-resource://webview 'unsafe-inline'; " +
      "script-src 'nonce-abc123'; font-src vscode-resource://webview; " +
      "connect-src 'none'; worker-src vscode-resource://webview blob:",
  );
});

test("the nonce is 16 random bytes as base64", () => {
  const first = getNonce();
  const second = getNonce();
  assert.match(first, /^[A-Za-z0-9+/]{22}==$/);
  assert.notEqual(first, second);
});

test("the built HTML rewrites relative assets, adds the nonce and injects the CSP", () => {
  const index =
    "<html><head><meta charset=\"utf-8\"></head><body>" +
    '<script type="module" crossorigin src="./assets/index-abc.js"></script>' +
    '<link rel="stylesheet" href="./assets/index-abc.css">' +
    "</body></html>";
  const html = buildWebviewHtml(index, {
    cspSource: "vscode-resource://webview",
    nonce: "nonce-1",
    assetUri: (relativePath) => `vscode-resource://webview/${relativePath}`,
  });

  assert.match(html, /src="vscode-resource:\/\/webview\/assets\/index-abc\.js"/);
  assert.match(html, /href="vscode-resource:\/\/webview\/assets\/index-abc\.css"/);
  assert.match(html, /<script nonce="nonce-1" type="module"/);
  assert.match(html, /http-equiv="Content-Security-Policy"/);
  assert.match(html, /default-src 'none'/);
  assert.doesNotMatch(html, /(?:src|href)="\.\//);
});

test("an existing nonce is not duplicated", () => {
  const html = buildWebviewHtml('<html><head></head><body><script nonce="old" src="./a.js"></script></body></html>', {
    cspSource: "vscode-resource://webview",
    nonce: "new",
    assetUri: (relativePath) => `vscode-resource://webview/${relativePath}`,
  });
  assert.match(html, /nonce="old"/);
  assert.doesNotMatch(html, /nonce="new"/);
});
