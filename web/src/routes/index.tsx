import { For } from "solid-js";
import { A } from "@solidjs/router";
import { conventions } from "../data/conventions";

export default function Index() {
  return (
    <div>
      <h1 class="text-3xl font-bold mb-2">Conventions</h1>
      <p class="text-slate-400 mb-8 max-w-2xl">
        Small, focused Solana programs I'm building to learn one pattern at a
        time. Each one is a self-contained Anchor workspace with LiteSVM tests.
      </p>
      <div class="grid gap-4 sm:grid-cols-2">
        <For each={conventions}>
          {(c) => (
            <A
              href={`/${c.slug}`}
              class="block rounded-lg border border-slate-800 bg-slate-900 p-5 hover:border-slate-600 transition"
            >
              <div class="flex items-center justify-between mb-2">
                <h2 class="font-semibold">{c.title}</h2>
                <span
                  class={`text-xs uppercase tracking-wider px-2 py-0.5 rounded ${
                    c.status === "shipped"
                      ? "bg-emerald-500/20 text-emerald-300"
                      : "bg-amber-500/20 text-amber-300"
                  }`}
                >
                  {c.status}
                </span>
              </div>
              <p class="text-sm text-slate-400 mb-3 line-clamp-3">
                {c.summary}
              </p>
              <div class="flex flex-wrap gap-1.5">
                <For each={c.topics}>
                  {(t) => (
                    <span class="text-xs bg-slate-800 text-slate-300 px-2 py-0.5 rounded">
                      {t}
                    </span>
                  )}
                </For>
              </div>
            </A>
          )}
        </For>
      </div>
    </div>
  );
}
