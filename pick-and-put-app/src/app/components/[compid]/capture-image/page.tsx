"use client";

import { Button, Card, Image, Select } from "antd";
import { useParams } from "next/navigation";
import { useContext, useState } from "react";
import { ImageRef } from "@/bindings";
import {
	CaptureArgsController,
	useCaptureArgs,
} from "@/components/capture-args";
import { ApiContext } from "@/components/layouts/context-provider";
import { unwrap, useApi, useFn, useWebP } from "@/lib/api";

export default function ComponentCaptureImage() {
	const compid = useParams().compid as string;
	const api = useContext(ApiContext);

	const { data: component, reload } = useApi(api.db_component_get, compid);

	const { src: oldImg } = useWebP(api, component?.image);

	const [feederId, $feederId] = useState<number>(1);

	const [cArgs, $cArgs] = useCaptureArgs();
	const {
		run: capture,
		running: capturing,
		result: imageRef,
	} = useFn(async () => {
		const camLeft = feederId < 15 || (feederId > 33 && feederId < 51);

		await api.head_move_to_feeder_wait
			.mutate(feederId, camLeft ? "CamLeft" : "CamRight")
			.then(unwrap);

		return api.camera_capture
			.query({ ...cArgs, side: camLeft ? "Left" : "Right" })
			.then(unwrap);
	});

	const { src: newImg } = useWebP(api, imageRef);

	return (
		<div className="flex justify-center gap-4">
			{oldImg && (
				<Card title="Old image">
					<Image src={oldImg} alt="Old Image" width={200} height={200} />
				</Card>
			)}

			<Card title={`New image for ${component?.name}`}>
				<div className="grid gap-4 grid-cols-2">
					<div className="grid gap-2 content-start">
						<Select
							options={Array.from({ length: 66 }).map((_, i) => ({
								label: ` ${i + 1}`,
								value: i + 1,
							}))}
							prefix="Currently on feeder: "
							onChange={(value) => $feederId(+value)}
							value={feederId}
						/>

						<CaptureArgsController args={cArgs} onChange={$cArgs} />

						<Button
							type={imageRef ? "default" : "primary"}
							loading={capturing}
							onClick={capture}
						>
							Capture image
						</Button>
					</div>

					<div className="w-[364px] aspect-square">
						{!capturing && newImg && <Image src={newImg} alt="New Image" />}
					</div>
				</div>
			</Card>
		</div>
	);
}
