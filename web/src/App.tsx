import type { JSX } from "solid-js";
import { A } from "@solidjs/router";

export default function App(props: { children?: JSX.Element }) {
  return (
    <div class="min-h-screen bg-slate-950 text-slate-100">
      <header class="border-b border-slate-800 px-6 py-4">
        <div class="max-w-5xl mx-auto flex items-center justify-between">
          <A href="/" class="text-lg font-semibold tracking-tight">
            Solana Conventions
          </A>
          <a
            href="https://github.com/Sok205/solana-conventions"
            target="_blank"
            rel="noreferrer"
            class="text-sm text-slate-400 hover:text-slate-200"
          >
            GitHub
          </a>
        </div>
      </header>
      <main class="px-6 py-10 max-w-5xl mx-auto">{props.children}</main>
    </div>
  );
}
