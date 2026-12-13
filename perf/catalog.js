// Test de charge du catalogue public (k6), contre l'API en build release
// (service api-perf de compose.test.yaml, 20 000 produits). `make test-perf`.
//
// Les seuils servent à détecter une régression de performance : la commande
// échoue (code de sortie ≠ 0) si l'un d'eux est dépassé. Ils sont fixés avec
// une marge large au-dessus des valeurs mesurées (voir le README) ; à
// resserrer si la machine de mesure est stable.
import { check } from "k6";
import http from "k6/http";

const BASE_URL = __ENV.BASE_URL || "http://api-perf:8080";

// Catégories des fixtures (feuilles et parentes) : listes de tailles variées
const CATEGORIES = ["maison", "bougies", "bougies-parfumees", "bijoux", "colliers", "jouets", "gastronomie"];

export const options = {
  scenarios: {
    catalogue: {
      executor: "constant-vus",
      vus: 20,
      duration: "20s",
    },
  },
  thresholds: {
    http_req_failed: ["rate<0.001"],
    "http_req_duration{name:menu}": ["p(95)<50"],
    "http_req_duration{name:category}": ["p(95)<50"],
    "http_req_duration{name:category_products}": ["p(95)<50"],
    "http_req_duration{name:product}": ["p(95)<50"],
    checks: ["rate>0.999"],
  },
};

function get(path, name) {
  const response = http.get(`${BASE_URL}${path}`, { tags: { name } });
  check(response, { [`${name} : 200`]: (r) => r.status === 200 });
  return response;
}

// Ce que charge le serveur Next pour afficher une catégorie puis un produit
export default function () {
  const slug = CATEGORIES[Math.floor(Math.random() * CATEGORIES.length)];
  get("/categories", "menu");
  get(`/categories/${slug}`, "category");
  const products = get(`/categories/${slug}/products?limit=50`, "category_products").json("items");
  if (products && products.length > 0) {
    const product = products[Math.floor(Math.random() * products.length)];
    get(`/products/${product.slug}`, "product");
  }
}
