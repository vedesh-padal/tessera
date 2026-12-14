import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";

import { STUB_VIEWS } from "./stub-views.js";

const manifest = JSON.parse(
  readFileSync(join(__dirname, "..", "..", "package.json"), "utf8"),
) as {
  activationEvents: string[];
  contributes: { views: { tessera: { id: string }[] } };
};

test("every contributed Tessera view has a registered stub provider", () => {
  const provided = new Map(STUB_VIEWS.map((view) => [view.id, view.message]));
  const views = manifest.contributes.views.tessera;

  assert.ok(views.length > 0);
  for (const view of views) {
    assert.ok(provided.has(view.id), `no provider for ${view.id}`);
    assert.match(provided.get(view.id) ?? "", /TASK-\d{3}/);
    assert.ok(
      manifest.activationEvents.includes(`onView:${view.id}`),
      `${view.id} has no activation event`,
    );
  }
});

test("the map is an editor tab, not a sidebar view", () => {
  assert.ok(!manifest.contributes.views.tessera.some((view) => view.id === "tessera.map"));
  assert.ok(!manifest.activationEvents.includes("onView:tessera.map"));
  assert.ok(manifest.activationEvents.includes("onCommand:tessera.openMap"));
});
