import { keepPreviousData, useQuery } from "@tanstack/react-query";

import { adminRequest } from "../../api";
import type { AdminProduct, AdminProductListItem, ListParams, NumberedPage } from "../../types";
import { adminKeys, listQueryString } from "../query-keys";

export const useGetProducts = (params: ListParams) =>
  useQuery({
    queryKey: adminKeys.productList(params),
    queryFn: ({ signal }) =>
      adminRequest<NumberedPage<AdminProductListItem>>(`/admin/products?${listQueryString(params)}`, { signal }),
    // La page précédente reste affichée pendant le chargement de la suivante
    placeholderData: keepPreviousData,
  });

export const useGetProduct = (id: string) =>
  useQuery({
    queryKey: adminKeys.product(id),
    queryFn: ({ signal }) => adminRequest<AdminProduct>(`/admin/products/${id}`, { signal }),
  });
