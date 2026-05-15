export type ConventionStatus = "wip" | "shipped";

export interface Convention {
  slug: string;
  title: string;
  summary: string;
  status: ConventionStatus;
  topics: string[];
  github_path: string;
}

export const conventions: Convention[] = [
  {
    slug: "hook-tally",
    title: "Token-2022 Transfer Hook",
    summary:
      "Small Anchor program that fires on every transfer of a Token-2022 mint and increments a per-mint counter PDA. Exercises ExtraAccountMetaList resolution end-to-end, with LiteSVM tests.",
    status: "shipped",
    topics: [
      "Token-2022",
      "Transfer Hook",
      "ExtraAccountMetaList",
      "PDA",
      "LiteSVM",
    ],
    github_path: "conventions/hook-tally",
  },
];
