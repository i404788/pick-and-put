"use client";

import { UploadOutlined } from "@ant-design/icons";
import {
	Button,
	Card,
	Table,
	type TableColumnType,
	Tag,
	Typography,
	type UploadProps,
} from "antd";
import {
	getComponentsFromPcbFile,
	KicadPcbFile,
	type PcbFileComponent,
} from "@/pnp-lib/pick_and_put_lib";

const { Text } = Typography;

import useMessage from "antd/es/message/useMessage";
import Dragger from "antd/es/upload/Dragger";
import { useRouter } from "next/navigation";
import { useContext, useEffect, useState } from "react";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap } from "@/lib/api";

export default function TestingPage() {
	const api = useContext(ApiContext);
	const $router = useRouter();
	const [$msg, Context] = useMessage();

	const [pcbFile, $pcbFile] = useState<KicadPcbFile>();
	const [components, $components] = useState<PcbFileComponent[]>();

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

	const columns: TableColumnType<PcbFileComponent>[] = [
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

	const existingFootprintIds = new Set<string>();

	useEffect(() => {
		api.db_component_list_ids
			.query()
			.then(unwrap)
			.then(async (ids) => {
				for (const id of ids) {
					const comp = await api.db_component_get.query(id).then(unwrap);
					if (comp.kicad_footprint) {
						existingFootprintIds.add(comp.kicad_footprint);
					}
				}
			});
	});

	function exists(comp: PcbFileComponent): boolean {
		return existingFootprintIds.has(comp.kicad_footprint_id);
	}

	function submitImport() {
		const filtered = components?.filter((comp) => !exists(comp));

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
								exists(comp) ? "opacity-50 line-through" : ""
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
