import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Suspense } from "react";

import { LoadMoreProducts } from "@/components/catalog/LoadMoreProducts";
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

      <header className="flex flex-col gap-2">
        <h1 className="text-2xl font-bold">{category.designation}</h1>
        <p className="text-neutral-600">{category.shortDescription}</p>
      </header>

      {category.children.length > 0 && (
        <nav aria-label="Sous-catégories">
          <ul className="flex flex-wrap gap-2">
            {category.children.map((child) => (
              <li key={child.slug}>
                <Link
                  href={categoryPath(child.slug)}
                  prefetch={true}
                  className="block rounded-full border border-neutral-300 bg-white px-3 py-1 text-sm hover:border-neutral-500"
                >
                  {child.designation}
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
