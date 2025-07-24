"use client";

import { WsServiceEvent } from "@/lib/ws.service";
import {
	CheckCircleOutlined,
	CloseCircleOutlined,
	SyncOutlined,
} from "@ant-design/icons";
import { Menu, Tag } from "antd";
import type { MenuItemType } from "antd/es/menu/interface";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { useContext, useEffect, useState } from "react";
import { WsContext } from "./context-provider";

type WsStatus = WsServiceEvent["type"];
export default function Navbar() {
	const ws = useContext(WsContext);
	const [wsStatus, $wsStatus] = useState<WsStatus>("initializing");
	ws.useEffectInternal((ev) => $wsStatus(ev.type));

	useEffect(() => {
		if (ws.isOpen()) {
			$wsStatus("ws-opened");
		}
	});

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
		{
			key: "/nozzles",
			label: <Link href="/nozzles">Nozzles</Link>,
			type: "item",
		},
	];

	return (
		<>
			<Menu
				theme="dark"
				mode="horizontal"
				selectedKeys={[pathname]}
				items={routes}
				style={{ flex: 1, minWidth: 0 }}
			/>

			{wsStatus === "initializing" && (
				<Tag icon={<SyncOutlined spin />} bordered={false} color="processing">
					Initializing
				</Tag>
			)}
			{wsStatus === "ws-opened" && (
				<Tag icon={<CheckCircleOutlined />} bordered={false} color="success">
					Connected
				</Tag>
			)}
			{wsStatus === "ws-errored" && (
				<Tag icon={<CloseCircleOutlined />} color="error">
					Errored
				</Tag>
			)}
		</>
	);
}
