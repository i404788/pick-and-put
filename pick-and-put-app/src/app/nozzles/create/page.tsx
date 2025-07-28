"use client";

import { Button, Card, Divider, Form, Image, Input, Radio } from "antd";
import FormItem from "antd/es/form/FormItem";
import { useRouter } from "next/navigation";
import { useContext, useEffect, useMemo, useState } from "react";
import { Nozzle } from "@/bindings";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useWebP } from "@/lib/api";

export default function TestingPage() {
	const api = useContext(ApiContext);
	const router = useRouter();

	const [nozzle, $nozzle] = useState<Nozzle>({
		id: new Crypto().randomUUID(),
		name: "",
		image: null!,
	});

	const [nowOnNozzleId, $nowOnNozzleId] = useState<number>(1);
	const imageSrc = useWebP(api, nozzle.image);

	async function submit() {
		if (!nozzle.image) {
			alert("Please capture the nozzle image first.");
			return;
		}

		await api.db_nozzle_put.mutate(nozzle).then(unwrap);
		router.push("/nozzles");
	}

	async function captureNozzle() {
		const imageRef = await api.camera_capture_nozzle
			.query(nowOnNozzleId, { side: "Back" })
			.then(unwrap);

		$nozzle({ ...nozzle, image: imageRef });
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

					<FormItem label="Name">
						<Input
							value={nozzle.name}
							onChange={(ev) => $nozzle({ ...nozzle, name: ev.target.value })}
						/>
					</FormItem>

					<FormItem label={null}>
						<div className="flex gap-2">
							<Button
								type={nozzle.image ? "default" : "primary"}
								onClick={captureNozzle}
							>
								Capture nozzle
							</Button>
							<Button
								type="primary"
								htmlType="submit"
								disabled={!nozzle.image}
								onClick={submit}
							>
								Submit
							</Button>
						</div>
					</FormItem>
				</Form>

				<Divider />

				{imageSrc && <Image src={imageSrc} />}
			</Card>
		</div>
	);
}
