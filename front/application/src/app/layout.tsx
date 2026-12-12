import type { Metadata } from "next";
import "./globals.css";

export const metadata: Metadata = {
  title: "rust-shop",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="fr">
      <body>{children}</body>
    </html>
  );
}
