import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";

import { PictureImage } from "@/components/catalog/PictureImage";
import { PriceTag } from "@/components/catalog/PriceTag";
import { PageLoading } from "@/components/PageLoading";
import { getProduct } from "@/lib/catalog";
import { pictureUrl } from "@/lib/media";
import { PLACEHOLDER_SLUG, categoryPath } from "@/lib/routes";

/**
 * On ne prérend PAS tous les produits au build (il peut y en avoir des
 * centaines de milliers). Le paramètre factice suffit à activer le
 * prérendu à la demande : un produit est rendu à sa première visite (ou à son
 * préchargement par un <Link prefetch>), puis servi en statique depuis le
 * cache.
 */
export function generateStaticParams() {
  return [{ slug: PLACEHOLDER_SLUG }];
}

export async function generateMetadata({ params }: PageProps<"/produit/[slug]">): Promise<Metadata> {
  "use cache";
  const { slug } = await params;
  const product = slug === PLACEHOLDER_SLUG ? null : await getProduct(slug);
  return product ? { title: product.metaTitle, description: product.metaDescription } : {};
}

export default function ProductPage({ params }: PageProps<"/produit/[slug]">) {
  return (
    <Suspense fallback={<PageLoading />}>
      <ProductContent params={params} />
    </Suspense>
  );
}

async function ProductContent({ params }: Pick<PageProps<"/produit/[slug]">, "params">) {
  const { slug } = await params;
  if (slug === PLACEHOLDER_SLUG) notFound();

  const product = await getProduct(slug);
  if (!product) notFound();

  const [mainPicture = null, ...otherPictures] = product.pictures;

  return (
    <article className="flex flex-col gap-6">
      {/* Photos dans l'ordre des positions. La première est l'élément
          principal de la page : chargée en priorité. */}
      <section aria-label="Photos" className="flex max-w-xl flex-col gap-3">
        <PictureImage
          picture={mainPicture}
          width={1200}
          height={1200}
          fallbackAlt={product.designation}
          priority
          className="aspect-square w-full rounded-lg"
        />
        {otherPictures.length > 0 && (
          <ul className="grid grid-cols-4 gap-3">
            {otherPictures.map((picture) => (
              <li key={picture.file}>
                {/* Vignette (filtre product_card), lien vers la photo en 1200 px */}
                <a href={pictureUrl(picture.file)} target="_blank" rel="noopener">
                  <PictureImage
                    picture={picture}
                    filter="product_card"
                    width={250}
                    height={250}
                    fallbackAlt={product.designation}
                    className="aspect-square w-full rounded"
                  />
                </a>
              </li>
            ))}
          </ul>
        )}
      </section>

      <header className="flex flex-col gap-2">
        <h1 className="text-2xl font-bold">{product.designation}</h1>
        <PriceTag price={product.price} />
      </header>

      <p className="text-neutral-600">{product.shortDescription}</p>
      <p>{product.longDescription}</p>

      {product.categories.length > 0 && (
        <nav aria-label="Catégories du produit" className="flex flex-col gap-2">
          <h2 className="font-semibold">Catégories</h2>
          <ul className="flex flex-wrap gap-2">
            {product.categories.map((category) => (
              <li key={category.slug}>
                <Link
                  href={categoryPath(category.slug)}
                  className="block rounded-full border border-neutral-300 bg-white px-3 py-1 text-sm hover:border-neutral-500"
                >
                  {category.designation}
                </Link>
              </li>
            ))}
          </ul>
        </nav>
      )}
    </article>
  );
}
