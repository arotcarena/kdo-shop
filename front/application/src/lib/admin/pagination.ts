export type PaginationRangeItem = number | "ellipsis";

const MAX_NUMBERED_PAGES = 5;

export function getPaginationRange(currentPage: number, pageCount: number): PaginationRangeItem[] {
  if (pageCount <= MAX_NUMBERED_PAGES) {
    return Array.from({ length: pageCount }, (_, index) => index + 1);
  }

  const previousSibling = Math.max(currentPage - 1, 1);
  const nextSibling = Math.min(currentPage + 1, pageCount);

  const showLeftEllipsis = previousSibling > 2;
  const showRightEllipsis = nextSibling < pageCount - 1;

  if (!showLeftEllipsis) {
    return [1, 2, 3, "ellipsis", pageCount];
  }

  if (!showRightEllipsis) {
    return [1, "ellipsis", pageCount - 2, pageCount - 1, pageCount];
  }

  return [1, "ellipsis", previousSibling, currentPage, nextSibling, "ellipsis", pageCount];
}
