import type { SceneLevel } from "@tessera/protocol";

import { LEVELS, LEVEL_LABELS } from "./levels.js";

export interface LevelTabsProps {
  active: SceneLevel | null;
  onSelect(level: SceneLevel): void;
  disabled?: boolean;
}

export function LevelTabs({ active, onSelect, disabled = false }: LevelTabsProps) {
  return (
    <div className="topbar__levels" role="tablist" aria-label="Level of detail">
      {LEVELS.map((level) => {
        const isActive = active === level;
        return (
          <button
            key={level}
            type="button"
            role="tab"
            className={`topbar__level${isActive ? " is-active" : ""}`}
            data-level={level}
            aria-selected={isActive}
            disabled={disabled}
            onClick={() => onSelect(level)}
          >
            {LEVEL_LABELS[level]}
          </button>
        );
      })}
    </div>
  );
}
