"use client";

import { FormEvent, useState } from "react";
import type { Reading } from "@/lib/types";

const VERDICT_LABEL: Record<Reading["verdict"], string> = {
  good: "Good",
  bad: "Bad",
  out_of_scope: "Out of scope",
};

export default function Home() {
  const [address, setAddress] = useState("");
  const [reading, setReading] = useState<Reading | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  async function onSubmit(e: FormEvent) {
    e.preventDefault();
    setLoading(true);
    setError(null);
    setReading(null);
    try {
      const res = await fetch(`/api/check?address=${encodeURIComponent(address)}`);
      const body = await res.json();
      if (!res.ok) {
        setError(body.error ?? "Something went wrong.");
      } else {
        setReading(body as Reading);
      }
    } catch {
      setError("Something went wrong.");
    } finally {
      setLoading(false);
    }
  }

  return (
    <main className="container">
      <h1>Lucky home number</h1>
      <p className="lead">
        Type your home address number, for example 1488/186, to see whether it is lucky.
      </p>

      <form onSubmit={onSubmit} className="form">
        <label htmlFor="address" className="sr-only">
          Home address number
        </label>
        <input
          id="address"
          value={address}
          onChange={(e) => setAddress(e.target.value)}
          placeholder="1488/186"
          maxLength={200}
          autoComplete="off"
        />
        <button type="submit" disabled={loading}>
          {loading ? "Checking…" : "Check"}
        </button>
      </form>

      {error && (
        <p className="error" role="alert">
          {error}
        </p>
      )}

      {reading && (
        <section className={`result ${reading.verdict}`} aria-live="polite">
          <div className="number">{reading.number}</div>
          <div>
            <h2>
              {reading.address}: {VERDICT_LABEL[reading.verdict]}
            </h2>
            <p className="reason">{reading.reason}</p>
          </div>
        </section>
      )}
    </main>
  );
}
