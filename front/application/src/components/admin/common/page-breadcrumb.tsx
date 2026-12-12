import { Fragment } from "react";
import Link from "next/link";

import {
  Breadcrumb,
  BreadcrumbItem,
  BreadcrumbLink,
  BreadcrumbList,
  BreadcrumbPage,
  BreadcrumbSeparator,
} from "@/components/admin/ui/breadcrumb";
import { cn } from "@/lib/admin/utils";

type PageBreadcrumbItem = {
  label: string;
  href?: string;
};

export function PageBreadcrumb({
  items,
  className,
  isAdminBreadcrumb = false,
}: {
  items: PageBreadcrumbItem[];
  className?: string;
  isAdminBreadcrumb?: boolean;
}) {
  return (
    <Breadcrumb className={cn(
      !isAdminBreadcrumb && '!mt-[128px] !mb-6 xl:!mt-[142px] xl:!mb-8',
      isAdminBreadcrumb && '!my-2 xl:!my-5.5',
      className
    )}>
      <BreadcrumbList>
        {items.map((item, index) => {
          const isLast = index === items.length - 1;

          return (
            <Fragment key={item.label}>
              <BreadcrumbItem>
                {isLast || !item.href ? (
                  <BreadcrumbPage>{item.label}</BreadcrumbPage>
                ) : (
                  <BreadcrumbLink render={<Link href={item.href} />}>
                    {item.label}
                  </BreadcrumbLink>
                )}
              </BreadcrumbItem>
              {!isLast && <BreadcrumbSeparator />}
            </Fragment>
          );
        })}
      </BreadcrumbList>
    </Breadcrumb>
  );
}
