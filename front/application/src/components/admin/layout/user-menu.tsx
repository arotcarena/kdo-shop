"use client";

import { ChevronsUpDownIcon, LogOutIcon } from "lucide-react";
import { useRouter } from "next/navigation";

import { Avatar, AvatarFallback } from "@/components/admin/ui/avatar";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/components/admin/ui/dropdown-menu";
import { clearAuthToken } from "@/lib/admin/auth";
import { useCurrentUserEmail } from "@/lib/admin/hooks/use-current-user";
import { cn } from "@/lib/admin/utils";

/** onNavigate : appelé sur chaque action (ex. pour fermer le drawer mobile) */
export function UserMenu({ className, onNavigate }: { className?: string; onNavigate?: () => void }) {
  const router = useRouter();
  const email = useCurrentUserEmail();

  const handleLogout = () => {
    clearAuthToken();
    onNavigate?.();
    router.push("/login");
  };

  return (
    <DropdownMenu>
      <DropdownMenuTrigger
        render={
          <button
            type="button"
            className={cn(
              "flex w-full cursor-pointer items-center gap-2 rounded-lg px-3 py-2 text-sm hover:bg-muted",
              className,
            )}
          />
        }
      >
        <Avatar size="sm">
          <AvatarFallback>{email?.[0]?.toUpperCase() ?? "?"}</AvatarFallback>
        </Avatar>
        <span className="flex-1 truncate text-left">{email}</span>
        <ChevronsUpDownIcon className="size-4 shrink-0 text-muted-foreground" />
      </DropdownMenuTrigger>

      <DropdownMenuContent align="start" className="w-(--anchor-width)">
        <DropdownMenuItem onClick={handleLogout} className="cursor-pointer">
          <LogOutIcon />
          Déconnexion
        </DropdownMenuItem>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
