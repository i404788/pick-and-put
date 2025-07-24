"use client";

import {
	CompDbContext,
	WsContext,
} from "@/components/layouts/context-provider";
import { getCapturedImageUrl } from "@/lib/captured-image-url";
import {
	CameraCapture,
	CameraCaptureNozzle,
	CameraSide,
	Component,
	NozzleType,
	WebpFile,
} from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Divider, Form, Image, Input, Radio } from "antd";
import FormItem from "antd/es/form/FormItem";
import { useRouter } from "next/navigation";
import { useContext, useMemo, useState } from "react";

export default function TestingPage() {
	const ws = useContext(WsContext);
	const db = useContext(CompDbContext);
	const router = useRouter();

	const [id, $id] = useState<string>();
	const [name, $name] = useState<string>();
	const [image, $image] = useState<WebpFile>();
	const [nozzle, $nozzle] = useState(1);

	const url = useMemo(
		() => (image ? getCapturedImageUrl(image) : null),
		[image],
	);

	function submit() {
		if (!id || !name || !image) return;
		const nozzleType = new NozzleType(id, name, image);
		db.NozzleTypePut(nozzleType);
		router.push("/nozzles");
	}

	async function captureNozzle() {
		const args = CameraCapture.flash(CameraSide.Back);
		const req = new CameraCaptureNozzle(nozzle, args);
		const image = await ws.sendRecv(req).then((r) => r.intoCapturedImage());
		$image(image.png);
	}

	return (
		<div className="flex justify-center">
			<Card className="max-w-3xl flex-1" title="Create Components">
				<Form name="basic" labelCol={{ span: 4 }} autoComplete="off">
					<FormItem label="On nozzle">
						<Radio.Group
							rootClassName="grid"
							value={nozzle}
							onChange={(val) => $nozzle(val.target.value)}
							options={Array.from({ length: 8 }).map((_, id) => ({
								label: id + 1,
								value: id + 1,
							}))}
						/>
					</FormItem>
					<FormItem label="Id">
						<Input value={id} onChange={(ev) => $id(ev.target.value)} />
					</FormItem>
					<FormItem label="Name">
						<Input value={name} onChange={(ev) => $name(ev.target.value)} />
					</FormItem>
					<FormItem label={null}>
						<div className="flex gap-2">
							<Button
								type={image ? "default" : "primary"}
								onClick={captureNozzle}
							>
								Capture nozzle
							</Button>
							<Button
								type="primary"
								htmlType="submit"
								disabled={!image}
								onClick={submit}
							>
								Submit
							</Button>
						</div>
					</FormItem>
				</Form>

				<Divider />

				{url && <Image src={url} />}
			</Card>
		</div>
	);
}
