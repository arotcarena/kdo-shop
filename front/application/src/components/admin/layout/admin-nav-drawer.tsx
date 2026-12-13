"use client";

import { MenuIcon, XIcon } from "lucide-react";
import { useState } from "react";

import { AdminButton } from "@/components/admin/ui/admin-button";
import {
  Drawer,
  DrawerContent,
  DrawerFooter,
  DrawerHeader,
  DrawerTitle,
  DrawerTrigger,
} from "@/components/admin/ui/drawer";

import { AdminLogo } from "./admin-logo";
import { AdminNav } from "./admin-nav";
import { UserMenu } from "./user-menu";

export function AdminNavDrawer() {
  const [open, setOpen] = useState(false);
  const close = () => setOpen(false);

  return (
    <Drawer open={open} onOpenChange={setOpen} swipeDirection="left">
      <DrawerTrigger render={<AdminButton variant="ghost" size="icon" aria-label="Ouvrir le menu" />}>
        <MenuIcon className="size-5" />
      </DrawerTrigger>

      <DrawerContent>
        <DrawerHeader className="relative">
          <DrawerTitle className="sr-only">Menu</DrawerTitle>
          <AdminLogo className="mx-auto mt-1.5" onClick={close} />
          <AdminButton
            variant="ghost"
            size="icon"
            aria-label="Fermer le menu"
            onClick={close}
            className="absolute top-3 left-4"
          >
            <XIcon className="size-5" />
          </AdminButton>
        </DrawerHeader>

        <div className="mt-6 flex-1 overflow-y-auto px-4">
          <AdminNav onNavigate={close} />
        </div>

        <DrawerFooter>
          <UserMenu onNavigate={close} />
        </DrawerFooter>
      </DrawerContent>
    </Drawer>
  );
}
