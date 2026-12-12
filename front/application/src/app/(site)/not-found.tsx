import { NotFoundMessage } from "@/components/NotFoundMessage";

/** notFound() appelé par une page du site : rendu dans le layout (site), header compris */
export default function NotFound() {
  return <NotFoundMessage />;
}
