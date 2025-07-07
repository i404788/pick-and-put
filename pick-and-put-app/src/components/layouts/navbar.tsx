import { Menu } from "antd";
import type { MenuItemType } from "antd/es/menu/interface";

import { useRouter } from "next/router";

export default function Navbar() {
	const router = useRouter();
	const routes: MenuItemType[] = [
		{ key: "/", label: "Home", type: "item" },
		{ key: "/testing", label: "Testing", type: "item" },
	];

	return (
		<Menu
			theme="dark"
			mode="horizontal"
			selectedKeys={[router.pathname]}
			onSelect={({ key }) => router.push(key)}
			items={routes}
			style={{ flex: 1, minWidth: 0 }}
		/>
	);
}
