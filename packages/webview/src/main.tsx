import { createRoot } from "react-dom/client";

import "../../design/tokens.css";
import "./harness.css";
import { App } from "./App.js";

const requested = new URLSearchParams(window.location.search).get("theme");
if (requested === "light" || requested === "dark" || requested === "hc") {
  document.documentElement.dataset.theme = requested;
}

const host = document.getElementById("root");
if (!host) {
  throw new Error("missing #root");
}
createRoot(host).render(<App />);
