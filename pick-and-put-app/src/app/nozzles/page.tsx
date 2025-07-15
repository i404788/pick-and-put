"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import type { DatabaseContext } from "@/lib/use-database";
import {
	type Component,
	FeederParams,
	NozzleType,
} from "@/pnp-lib/pick_and_put_lib";
import {
	DeleteOutlined,
	EllipsisOutlined,
	ImportOutlined,
	SlidersOutlined,
	TagOutlined,
} from "@ant-design/icons";
import { Button, Dropdown, List, Space } from "antd";
import type { ItemType } from "antd/es/menu/interface";
import type { MessageInstance } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import Link from "next/link";
import { useRouter } from "next/navigation";
import React, { useContext, useMemo } from "react";

const IconText = ({ icon, text }: { icon: React.FC; text: string }) => (
	<Space>
		{React.createElement(icon)}
		{text}
	</Space>
);

function NozzleItem(props: {
	nozzle: NozzleType;
	db: DatabaseContext;
	msg: MessageInstance;
}): React.ReactNode {
	const router = useRouter();
	const { nozzle, db, msg } = props;
	const actions: React.ReactNode[] = [];

	const items: ItemType[] = [
		{
			key: "params",
			label: "Create Feeder Params",
			icon: <SlidersOutlined />,
			disabled: !!nozzle.image,
			onClick: () => {
				const params = db.paramCreate();
				db.compSetParamId(nozzle.id, params.id);
				msg.success(`Created & Connected feeder params`);
				router.push(`/feeder-params/${params.id}`);
			},
		},
		{
			key: "remove",
			label: "Remove",
			icon: <DeleteOutlined />,
			onClick: () => {
				db.compRemove(nozzle.id);
				msg.success(`Removed component ${nozzle.name}`);
			},
		},
	];

	actions.push(
		<Dropdown menu={{ items }}>
			<a className="flex content-center gap-2" href="#">
				Actions
				<EllipsisOutlined className="mt-1" />
			</a>
		</Dropdown>,
	);

	return (
		<List.Item key={nozzle.id} actions={actions}>
			<List.Item.Meta title={nozzle.name} description={nozzle.dd} />
		</List.Item>
	);
}

export default function NozzlesPage() {
	const [msg, ConsumeContext] = useMessage();
	const db = useContext(CompDbContext);
	const items = useMemo(() => db.compGetAll(), [db]);

	return (
		<div className="grid max-w-6xl mx-auto">
			{ConsumeContext}

			<div className="flex justify-end">
				<Button
					type="primary"
					href="/components/import"
					icon={<ImportOutlined />}
				>
					Import KiCad
				</Button>
			</div>

			<List
				dataSource={items}
				pagination={false}
				size="large"
				itemLayout="vertical"
				renderItem={(item) => <NozzleItem nozzle={item} db={db} msg={msg} />}
			/>
		</div>
	);
}
