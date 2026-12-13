import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("next/cache", () => ({ revalidateTag: vi.fn() }));
vi.mock("next/headers", () => ({ cookies: vi.fn() }));
vi.mock("./session", () => ({ verifyAdminToken: vi.fn() }));

const { revalidateTag } = await import("next/cache");
const { cookies } = await import("next/headers");
const { verifyAdminToken } = await import("./session");
const { revalidateCatalog } = await import("./revalidate");

function withCookie(token: string | undefined) {
  vi.mocked(cookies).mockResolvedValue({
    get: (name: string) => (name === "kdo_admin_token" && token ? { name, value: token } : undefined),
  } as unknown as Awaited<ReturnType<typeof cookies>>);
}

beforeEach(() => {
  vi.mocked(revalidateTag).mockReset();
  vi.mocked(verifyAdminToken).mockReset();
});

describe("revalidateCatalog (server action)", () => {
  it("invalide tout de suite les données en cache du site", async () => {
    withCookie("token-admin");
    vi.mocked(verifyAdminToken).mockReturnValue({ sub: "1", email: "a", roles: ["ROLE_ADMIN"], exp: 0 });

    await revalidateCatalog(["products", "categories"]);
    expect(verifyAdminToken).toHaveBeenCalledWith("token-admin");
    expect(revalidateTag).toHaveBeenCalledTimes(2);
    expect(revalidateTag).toHaveBeenCalledWith("products", { expire: 0 });
    expect(revalidateTag).toHaveBeenCalledWith("categories", { expire: 0 });
  });

  it("refuse un appelant qui n'est pas admin", async () => {
    withCookie(undefined);
    vi.mocked(verifyAdminToken).mockReturnValue(null);
    await expect(revalidateCatalog(["products"])).rejects.toThrow("Accès refusé");
    expect(revalidateTag).not.toHaveBeenCalled();
  });

  it("ignore un tag inconnu (point d'entrée public)", async () => {
    withCookie("token-admin");
    vi.mocked(verifyAdminToken).mockReturnValue({ sub: "1", email: "a", roles: ["ROLE_ADMIN"], exp: 0 });
    await revalidateCatalog(["products", "users" as never]);
    expect(revalidateTag).toHaveBeenCalledExactlyOnceWith("products", { expire: 0 });
  });
});
