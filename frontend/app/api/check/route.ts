import { NextRequest, NextResponse } from "next/server";

// Forward the check to the Rust API, so the browser only ever talks to this site.
export async function GET(req: NextRequest) {
  const backend = process.env.BACKEND_URL ?? "http://localhost:8080";
  const address = req.nextUrl.searchParams.get("address") ?? "";
  const url = `${backend.replace(/\/$/, "")}/api/check?address=${encodeURIComponent(address)}`;
  try {
    const res = await fetch(url, { cache: "no-store" });
    const body = await res.json();
    return NextResponse.json(body, { status: res.status });
  } catch {
    return NextResponse.json(
      { error: "The lucky number service isn't reachable right now." },
      { status: 502 },
    );
  }
}
