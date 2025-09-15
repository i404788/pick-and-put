"use client";

import { Menu } from "antd";
import type { ItemType } from "antd/es/menu/interface";
import Link from "next/link";
import { usePathname } from "next/navigation";
import { useContext } from "react";
import { ApiContext } from "./context-provider";

export default function Navbar() {
  const api = useContext(ApiContext);
  // const [wsStatus, $wsStatus] = useState<WsStatus>("initializing");
  // ws.useEffectInternal((ev) => $wsStatus(ev.type));

  // useEffect(() => {
  // 	if (ws.isOpen()) {
  // 		$wsStatus("ws-opened");
  // 	}
  // });

  const pathname = usePathname();
  const routes: ItemType[] = [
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
      key: "/feeders",
      label: <Link href="/feeders">Feeders</Link>,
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
    {
      key: "/trays",
      label: <Link href="/trays">Trays</Link>,
      type: "item",
    },
    {
      key: "/programs",
      label: <Link href="/programs">Programs</Link>,
      type: "item",
    },
    {
      key: "/active",
      label: "Active",
      type: "submenu",
      children: [
        {
          key: "/active/feeders",
          label: <Link href="/active/feeders">Active Feeders</Link>,
          type: "item",
        },
        {
          key: "/active/nozzles",
          label: <Link href="/active/nozzles">Active Nozzles</Link>,
          type: "item",
        },
        {
          key: "/active/run",
          label: <Link href="/active/run">Active Run</Link>,
          type: "item",
        },
      ],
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

      {/* {wsStatus === "initializing" && (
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
			)} */}
    </>
  );
}
