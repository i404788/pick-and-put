"use client";

import { Menu } from "antd";
import type { MenuItemType } from "antd/es/menu/interface";
import { usePathname } from "next/navigation";

export default function Navbar() {
	const pathname = usePathname();
	const routes: MenuItemType[] = [
		{ key: "/", label: "Home", type: "item" },
		{ key: "/testing", label: "Testing", type: "item" },
	];

	return (
		<Menu
			theme="dark"
			mode="horizontal"
			selectedKeys={[pathname]}
			onSelect={({ key }) => window.history.pushState(null, "", key)}
			items={routes}
			style={{ flex: 1, minWidth: 0 }}
		/>
	);
}
