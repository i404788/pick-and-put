"use client";

import { CompDbContext } from "@/components/layouts/context-provider";
import {
	Component,
	getComponentsFromPcbFile,
	KicadPcbFile,
} from "@/pnp-lib/pick_and_put_lib";
import { UploadOutlined } from "@ant-design/icons";
import {
	Button,
	Card,
	Collapse,
	type CollapseProps,
	Form,
	FormProps,
	Input,
	Table,
	TableColumnType,
	Tag,
	Typography,
	UploadProps,
} from "antd";

const { Text } = Typography;

import FormItem from "antd/es/form/FormItem";
import useMessage from "antd/es/message/useMessage";
import Dragger from "antd/es/upload/Dragger";
import { useRouter } from "next/navigation";
import { useContext, useState } from "react";

type ComponentForm = {
	id: string;
	name: string;
	remember?: string;
};

export default function TestingPage() {
	const db = useContext(CompDbContext);
	const $router = useRouter();
	const [$msg, Context] = useMessage();

	const [pcbFile, $pcbFile] = useState<KicadPcbFile>();
	const [components, $components] = useState<Component[]>();

	const props: UploadProps = {
		name: "file",
		accept: ".kicad_pcb,.kicad_mod",
		async action(file) {
			try {
				const buff = await file.bytes();
				const kicadFile = new KicadPcbFile(file.name, buff);
				const comps = getComponentsFromPcbFile(kicadFile);

				$pcbFile(kicadFile);
				$components(comps);

				return "";
			} catch (error) {
				console.error("Error processing file:", error);
				$msg.error(`Error processing file: ${error}`);
				throw error;
			}
		},
	};

	const columns: TableColumnType<Component>[] = [
		{
			title: "Name",
			dataIndex: "name",
			ellipsis: true,
			width: 100,
		},
		{
			title: "Footprint",
			dataIndex: "kicad_footprint",
			ellipsis: true,
			width: 300,
		},
		{
			title: "Value",
			dataIndex: "value",
			render: (value) => (
				<Tag style={{ maxWidth: "100%" }}>
					<Text ellipsis>{value}</Text>
				</Tag>
			),
			ellipsis: true,
			width: 120,
		},
		{
			title: "Description",
			dataIndex: "description",
			render: (value) => (
				<Text type="secondary" ellipsis>
					{value}
				</Text>
			),
		},
	];

	function exists(id: string) {
		return db.exists_component(id);
	}

	function submitImport() {
		const filtered = components?.filter((comp) => !exists(comp.id));
		for (const component of filtered ?? []) {
			if (exists(component.id)) continue;
			db.put_component(component);
		}

		$msg.success(`${filtered?.length} components imported`);
		$router.push("/components");
	}

	return (
		<div className="flex justify-center">
			{Context}

			<Card className="max-w-6xl flex-1" title="Create Components">
				{!components && (
					<div className="max-w-xl mx-auto aspect-video">
						<Dragger {...props}>
							<p className="ant-upload-drag-icon">
								<UploadOutlined />
							</p>
							<p className="ant-upload-text">
								Click or drag file to this area to upload your Kicad PCB file
							</p>
						</Dragger>
					</div>
				)}

				{components && (
					<>
						<Table
							rowKey="id"
							size="small"
							pagination={{ defaultPageSize: 25 }}
							dataSource={components}
							columns={columns}
							rowClassName={(comp) =>
								exists(comp.id) ? "opacity-50 line-through" : ""
							}
						/>

						<div className="flex justify-end">
							<Button type="primary" onClick={submitImport}>
								Importeer
							</Button>
						</div>
					</>
				)}
			</Card>
		</div>
	);
}
