"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import { getCapturedImageUrl } from "@/lib/captured-image-url";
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
	PlusOutlined,
	SlidersOutlined,
	TagOutlined,
} from "@ant-design/icons";
import { Avatar, Button, Dropdown, Image, List, Space } from "antd";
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

	const items: ItemType[] = [];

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
			<List.Item.Meta
				avatar={<Avatar size="large" src={getCapturedImageUrl(nozzle.image)} />}
				title={nozzle.id}
				description={nozzle.name}
			/>
		</List.Item>
	);
}

export default function NozzlesPage() {
	const [msg, ConsumeContext] = useMessage();
	const db = useContext(CompDbContext);
	const items = useMemo(() => db.NozzleTypeFindAll(), [db]);

	return (
		<div className="grid max-w-6xl mx-auto">
			{ConsumeContext}

			<div className="flex justify-end">
				<Button type="primary" href="/nozzles/create" icon={<PlusOutlined />}>
					Create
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
