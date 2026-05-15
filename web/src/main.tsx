/* @refresh reload */
import { render } from "solid-js/web";
import { Router, Route } from "@solidjs/router";
import App from "./App";
import Index from "./routes/index";
import Convention from "./routes/convention";
import "./styles.css";

const root = document.getElementById("root");

if (!root) {
  throw new Error("Root element #root not found");
}

render(
  () => (
    <Router root={App}>
      <Route path="/" component={Index} />
      <Route path="/:slug" component={Convention} />
    </Router>
  ),
  root,
);
