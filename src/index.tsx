import { StrictMode } from "react";
import { createRoot } from "react-dom/client";

import { App } from "./App";
import { loadMessages } from "./i18n";
import { setupShortcuts } from "./shortcuts";

import "./index.scss";

setupShortcuts();
await loadMessages();

createRoot(document.getElementById("root") as Element).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
