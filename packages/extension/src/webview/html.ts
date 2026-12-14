import { randomBytes } from "node:crypto";

/** Exact CSP from `04 §11.2`; the same nonce goes into every script tag. */
export function contentSecurityPolicy(cspSource: string, nonce: string): string {
  return [
    "default-src 'none'",
    `img-src ${cspSource} data:`,
    `style-src ${cspSource} 'unsafe-inline'`,
    `script-src 'nonce-${nonce}'`,
    `font-src ${cspSource}`,
    "connect-src 'none'",
    `worker-src ${cspSource} blob:`,
  ].join("; ");
}

/** 16 random bytes, base64: one nonce per webview HTML load. */
export function getNonce(): string {
  return randomBytes(16).toString("base64");
}

export interface WebviewHtmlOptions {
  cspSource: string;
  nonce: string;
  /** `webview.asWebviewUri` in production; a fake in tests. */
  assetUri: (relativePath: string) => string;
}

/**
 * Rewrites Vite's relative asset URLs to webview URIs, then adds the nonce to
 * the module script and the CSP meta to the head. The bundle stays `base: "./"`.
 */
export function buildWebviewHtml(indexHtml: string, options: WebviewHtmlOptions): string {
  const csp = contentSecurityPolicy(options.cspSource, options.nonce);
  const withAssets = indexHtml.replace(
    /(src|href)="\.\/([^"]+)"/g,
    (_match, attribute: string, relativePath: string) =>
      `${attribute}="${options.assetUri(relativePath)}"`,
  );
  const withNonce = withAssets.replace(
    /<script\b(?![^>]*\bnonce=)/g,
    `<script nonce="${options.nonce}"`,
  );
  const meta = `<meta http-equiv="Content-Security-Policy" content="${csp}">`;
  if (/<head>/i.test(withNonce)) {
    return withNonce.replace(/<head>/i, `<head>\n    ${meta}`);
  }
  return `${meta}\n${withNonce}`;
}
