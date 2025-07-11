"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import { DatabaseContext } from "@/lib/use-database";
import { Component } from "@/pnp-lib/pick_and_put_lib";
import {
	DeleteOutlined,
	EllipsisOutlined,
	ImportOutlined,
	SlidersOutlined,
	TagOutlined,
} from "@ant-design/icons";
import { Button, Dropdown, List, Space } from "antd";
import { ItemType } from "antd/es/menu/interface";
import { MessageInstance } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import Link from "next/link";
import React, { useContext, useMemo } from "react";

const IconText = ({ icon, text }: { icon: React.FC; text: string }) => (
	<Space>
		{React.createElement(icon)}
		{text}
	</Space>
);

function ComponentItem(props: {
	item: Component;
	db: DatabaseContext;
	msg: MessageInstance;
}): React.ReactNode {
	const { item, db, msg } = props;
	const actions: React.ReactNode[] = [];

	const items: ItemType[] = [
		{
			key: "remove",
			label: "Remove",
			icon: <DeleteOutlined />,
			onClick: () => {
				db.remove_component(item.id);
				msg.success(`Removed component ${item.name}`);
			},
		},
	];

	if (item.value) {
		actions.push(<IconText key="value" icon={TagOutlined} text={item.value} />);
	}

	if (item.feeder_param_id) {
		actions.push(
			<Link href={`/feeder-params/${item.feeder_param_id}`} key="params">
				<IconText
					key="params-present"
					icon={SlidersOutlined}
					text="Feeder Params"
				/>
			</Link>,
		);
	}

	actions.push(
		<Dropdown menu={{ items }}>
			<a className="flex content-center gap-2" href="#">
				Actions
				<EllipsisOutlined className="mt-1" />
			</a>
		</Dropdown>,
	);

	return (
		<List.Item key={item.id} actions={actions}>
			<List.Item.Meta title={item.name} description={item.description} />
		</List.Item>
	);
}

export default function TestingPage() {
	const [msg, ConsumeContext] = useMessage();
	const db = useContext(CompDbContext);
	const items = useMemo(() => db.get_components(), [db]);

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
				renderItem={(item) => <ComponentItem item={item} db={db} msg={msg} />}
			/>
		</div>
	);
}
