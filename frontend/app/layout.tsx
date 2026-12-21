import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "Lucky home number",
  description: "Check whether your home address number is lucky",
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="th">
      <body>{children}</body>
    </html>
  );
}
