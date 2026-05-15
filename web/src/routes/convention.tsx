import { For, Show } from "solid-js";
import { useParams, A } from "@solidjs/router";
import { conventions } from "../data/conventions";

export default function Convention() {
  const params = useParams();
  const convention = () => conventions.find((c) => c.slug === params.slug);

  return (
    <Show
      when={convention()}
      fallback={
        <div>
          <p class="text-slate-400 mb-4">Convention not found.</p>
          <A href="/" class="text-emerald-400 underline">
            ← back
          </A>
        </div>
      }
    >
      {(c) => (
        <div>
          <A
            href="/"
            class="text-sm text-slate-400 hover:text-slate-200 mb-6 inline-block"
          >
            ← all conventions
          </A>
          <div class="flex items-center gap-3 mb-3">
            <h1 class="text-3xl font-bold">{c().title}</h1>
            <span
              class={`text-xs uppercase tracking-wider px-2 py-0.5 rounded ${
                c().status === "shipped"
                  ? "bg-emerald-500/20 text-emerald-300"
                  : "bg-amber-500/20 text-amber-300"
              }`}
            >
              {c().status}
            </span>
          </div>
          <p class="text-slate-300 mb-6 max-w-2xl">{c().summary}</p>
          <div class="flex flex-wrap gap-1.5 mb-8">
            <For each={c().topics}>
              {(t) => (
                <span class="text-xs bg-slate-800 text-slate-300 px-2 py-0.5 rounded">
                  {t}
                </span>
              )}
            </For>
          </div>
          <a
            href={`https://github.com/Sok205/solana-conventions/tree/main/${c().github_path}`}
            target="_blank"
            rel="noreferrer"
            class="inline-block rounded bg-emerald-500/20 text-emerald-300 hover:bg-emerald-500/30 px-4 py-2 text-sm"
          >
            View source on GitHub →
          </a>
        </div>
      )}
    </Show>
  );
}
