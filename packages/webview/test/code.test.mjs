import assert from "node:assert/strict";
import { test } from "node:test";

import {
  CODE_LINE_HEIGHT_WORLD,
  CODE_MIN_FONT_PX,
  codeFontPx,
  codeLineHeightPx,
  codeLinesVisible,
  gutterDigits,
  gutterWidthWorld,
} from "../src/code.ts";

test("code card font and line height scale from world metrics", () => {
  assert.equal(codeFontPx(1.6), 11);
  assert.equal(codeLineHeightPx(1.6), 14);
  assert.equal(CODE_LINE_HEIGHT_WORLD, 9);
  assert.equal(codeFontPx(0.5), CODE_MIN_FONT_PX);
  assert.equal(codeLineHeightPx(1.0), 9);
  assert.equal(codeLineHeightPx(1.1), 10);
  assert.equal(codeLineHeightPx(1.6), 14);
});

test("code lines hide below the 10 px screen line-height threshold", () => {
  assert.equal(codeLinesVisible(1.0), false);
  assert.equal(codeLinesVisible(1.05), false);
  assert.equal(codeLinesVisible(1.06), true);
  assert.equal(codeLinesVisible(1.6), true);
});

test("gutter digits cover absolute line numbers and size the world gutter", () => {
  assert.equal(gutterDigits(1, 6), 1);
  assert.equal(gutterDigits(9, 2), 2);
  assert.equal(gutterDigits(99, 2), 3);
  assert.equal(gutterDigits(1, 1), 1);
  assert.ok(gutterWidthWorld(99, 2) > gutterWidthWorld(9, 2));
  assert.equal(gutterWidthWorld(9, 2), 2 * 7 * 0.62);
});
