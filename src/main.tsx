import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import OverlayHud from "./OverlayHud";
import "./styles.css";

const isOverlay =
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("mode") === "overlay";

if (isOverlay) {
  document.documentElement.classList.add("overlay-mode");
  document.body.classList.add("overlay-mode");
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>{isOverlay ? <OverlayHud /> : <App />}</React.StrictMode>,
);
