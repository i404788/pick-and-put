"use client";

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
import React, { useContext } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { type Api, useApi } from "@/lib/api";

const IconText = ({ icon, text }: { icon: React.FC; text: string }) => (
	<Space>
		{React.createElement(icon)}
		{text}
	</Space>
);

function ComponentItem(props: {
	compId: string;
	api: Api;
	msg: MessageInstance;
}): React.ReactNode {
	const router = useRouter();
	const actions: React.ReactNode[] = [];
	const { data: item, error } = useApi(
		props.api.db_component_get.query,
		props.compId,
	);

	if (error) {
		return <div>Error loading component: {error.kind}</div>;
	}

	if (!item) {
		return "loading " + props.compId;
	}

	const items: ItemType[] = [
		{
			key: "params",
			label: "Create Feeder Params",
			icon: <SlidersOutlined />,
			disabled: !!item?.feeder_param_id,
			onClick: () => {
				// const params = db.paramCreate();
				// db.compSetParamId(item.id, params.id);
				// msg.success(`Created & Connected feeder params`);
				// router.push(`/feeder-params/${params.id}`);
			},
		},
		{
			key: "remove",
			label: "Remove",
			icon: <DeleteOutlined />,
			onClick: () => {
				// db.compRemove(item.id);
				// msg.success(`Removed component ${item.name}`);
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
	const api = useContext(ApiContext);
	const { data: ids } = useApi(() => api.db_component_list_ids.query());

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
				dataSource={ids}
				pagination={false}
				size="large"
				itemLayout="vertical"
				renderItem={(id) => <ComponentItem compId={id} api={api} msg={msg} />}
			/>
		</div>
	);
}
