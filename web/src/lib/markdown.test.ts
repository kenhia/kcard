import { describe, expect, it } from "vitest";
import { renderMarkdown } from "./markdown";

describe("renderMarkdown", () => {
  it("renders headings and emphasis", () => {
    const html = renderMarkdown("# hello\n\n**bold** and *em*");
    expect(html).toContain("<h1>hello</h1>");
    expect(html).toContain("<strong>bold</strong>");
    expect(html).toContain("<em>em</em>");
  });

  it("preserves http(s) and mailto links", () => {
    const html = renderMarkdown(
      "[site](https://example.com) and [mail](mailto:k@example.com)",
    );
    expect(html).toContain('href="https://example.com"');
    expect(html).toContain('href="mailto:k@example.com"');
  });

  it("strips <script> tags", () => {
    const html = renderMarkdown("hi <script>alert(1)</script> there");
    expect(html).not.toContain("<script");
    expect(html).not.toContain("alert(1)");
  });

  it("removes inline on* event handlers", () => {
    const html = renderMarkdown('<a href="https://x" onclick="bad()">x</a>');
    expect(html).not.toMatch(/onclick=/i);
  });

  it("strips javascript: URLs", () => {
    const html = renderMarkdown("[bad](javascript:alert(1))");
    expect(html).not.toMatch(/javascript:/i);
  });

  it("renders GFM fenced code", () => {
    const html = renderMarkdown("```\nlet x = 1;\n```");
    expect(html).toMatch(/<pre><code/);
    expect(html).toContain("let x = 1;");
  });

  it("returns empty string for empty input", () => {
    expect(renderMarkdown("")).toBe("");
  });
});
