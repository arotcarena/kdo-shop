import Link from "next/link";

export default function NotFound() {
  return (
    <div className="flex flex-col gap-4">
      <h1 className="text-2xl font-bold">Page introuvable</h1>
      <Link href="/" className="underline underline-offset-4">
        Retour à l&apos;accueil
      </Link>
    </div>
  );
}
