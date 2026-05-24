import DOMPurify, { type Config } from "dompurify";
import { marked } from "marked";

// Configure marked: GFM enabled, no async (lets us return a string).
marked.setOptions({ gfm: true, breaks: false, async: false });

// Per research.md D17: default DOMPurify allowlist plus explicit denials
// for `<script>`, inline `on*` handlers, and `javascript:` URLs.
// DOMPurify already removes script tags and on* attributes by default;
// these options make that explicit and defensive.
const PURIFY_CONFIG: Config = {
  FORBID_TAGS: ["script", "style", "iframe", "object", "embed", "form"],
  FORBID_ATTR: ["style", "on*"] as unknown as string[],
  ALLOWED_URI_REGEXP: /^(?:(?:https?|mailto|tel):|[#/])/i,
  USE_PROFILES: { html: true },
  RETURN_TRUSTED_TYPE: false,
};

export function renderMarkdown(src: string): string {
  if (!src) return "";
  const html = marked.parse(src, { async: false }) as string;
  return DOMPurify.sanitize(html, PURIFY_CONFIG) as unknown as string;
}
