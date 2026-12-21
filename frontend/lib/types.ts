export type Verdict = "good" | "bad" | "out_of_scope";

export interface Reading {
  address: string;
  number: number;
  verdict: Verdict;
  reason: string;
  message: string;
}
