"use client";

import { Menu } from "antd";
import type { MenuItemType } from "antd/es/menu/interface";
import Link from "next/link";
import { usePathname } from "next/navigation";

export default function Navbar() {
	const pathname = usePathname();
	const routes: MenuItemType[] = [
		{
			key: "/",
			label: <Link href="/">Home</Link>,
			type: "item",
		},
		{
			key: "/testing",
			label: <Link href="/testing">Testing</Link>,
			type: "item",
		},
		{
			key: "/components",
			label: <Link href="/components">Components</Link>,
			type: "item",
		},
	];

	return (
		<Menu
			theme="dark"
			mode="horizontal"
			selectedKeys={[pathname]}
			items={routes}
			style={{ flex: 1, minWidth: 0 }}
		/>
	);
}
