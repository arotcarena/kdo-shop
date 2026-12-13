import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";

import { LoadMoreProducts } from "@/components/catalog/LoadMoreProducts";
import { PictureImage } from "@/components/catalog/PictureImage";
import { ProductCardItem, productGridClass } from "@/components/catalog/ProductCardItem";
import { PageLoading } from "@/components/PageLoading";
import { type MenuNode, getCategory, getCategoryProducts, getCategoryTree } from "@/lib/catalog";
import { PLACEHOLDER_SLUG, categoryPath } from "@/lib/routes";

/**
 * Toutes les catégories sont prérendues au build (elles sont peu nombreuses) :
 * pages 100 % statiques. Une catégorie créée après le build est rendue à sa
 * première visite, puis mise en cache à son tour.
 */
export async function generateStaticParams() {
  const slugs: { slug: string }[] = [];
  const collect = (nodes: MenuNode[]) => {
    for (const node of nodes) {
      slugs.push({ slug: node.slug });
      collect(node.children);
    }
  };
  collect(await getCategoryTree());
  return slugs.length > 0 ? slugs : [{ slug: PLACEHOLDER_SLUG }];
}

export async function generateMetadata({ params }: PageProps<"/categorie/[slug]">): Promise<Metadata> {
  "use cache";
  const { slug } = await params;
  const category = slug === PLACEHOLDER_SLUG ? null : await getCategory(slug);
  return category ? { title: category.metaTitle, description: category.metaDescription } : {};
}

export default function CategoryPage({ params }: PageProps<"/categorie/[slug]">) {
  // params est lu DANS le Suspense : Next peut servir instantanément la
  // coquille de la page pour un slug pas encore en cache
  return (
    <Suspense fallback={<PageLoading />}>
      <CategoryContent params={params} />
    </Suspense>
  );
}

async function CategoryContent({ params }: Pick<PageProps<"/categorie/[slug]">, "params">) {
  const { slug } = await params;
  if (slug === PLACEHOLDER_SLUG) notFound();

  // Les deux appels partent en parallèle
  const [category, products] = await Promise.all([getCategory(slug), getCategoryProducts(slug)]);
  if (!category) notFound();

  return (
    <article className="flex flex-col gap-6">
      {category.parent && (
        <Link href={categoryPath(category.parent.slug)} className="text-sm underline-offset-4 hover:underline">
          ← {category.parent.designation}
        </Link>
      )}

      {/* Grande photo (1200 × 675) : l'élément principal de la page, chargé en priorité */}
      {category.largePicture && (
        <PictureImage
          picture={category.largePicture}
          width={1200}
          height={675}
          fallbackAlt={category.designation}
          priority
          className="aspect-video w-full max-w-5xl rounded-lg"
        />
      )}

      <header className="flex flex-col gap-2">
        <h1 className="text-2xl font-bold">{category.designation}</h1>
        <p className="text-neutral-600">{category.shortDescription}</p>
      </header>

      {category.children.length > 0 && (
        <nav aria-label="Sous-catégories">
          <ul className="grid grid-cols-2 gap-3 sm:grid-cols-3 lg:grid-cols-5 xl:grid-cols-6">
            {category.children.map((child) => (
              <li key={child.slug}>
                {/* Card de sous-catégorie : sa petite photo (250 × 250) */}
                <Link
                  href={categoryPath(child.slug)}
                  prefetch={true}
                  className="flex h-full flex-col gap-2 rounded-lg border border-neutral-200 bg-white p-2 text-sm hover:border-neutral-400"
                >
                  <PictureImage
                    picture={child.smallPicture}
                    width={250}
                    height={250}
                    fallbackAlt={child.designation}
                    className="aspect-square w-full rounded"
                  />
                  <span className="text-center font-medium">{child.designation}</span>
                </Link>
              </li>
            ))}
          </ul>
        </nav>
      )}

      <p>{category.longDescription}</p>

      <section aria-label="Produits">
        {products.items.length === 0 ? (
          <p className="text-neutral-500">Aucun produit dans cette catégorie.</p>
        ) : (
          <ul className={productGridClass}>
            {products.items.map((product) => (
              <ProductCardItem key={product.id} product={product} />
            ))}
          </ul>
        )}
        {products.nextCursor && <LoadMoreProducts categorySlug={slug} cursor={products.nextCursor} />}
      </section>
    </article>
  );
}
