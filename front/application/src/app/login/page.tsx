import { Suspense } from "react";

import { Login } from "@/components/admin/login";

export default function LoginPage() {
  // useSearchParams (destination après connexion) doit être dans un Suspense
  return (
    <Suspense>
      <Login />
    </Suspense>
  );
}
