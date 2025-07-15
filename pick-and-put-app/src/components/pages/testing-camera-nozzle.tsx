"use client";
import { WebSocketService } from "@/lib/ws.service";
import {
	CameraCapture,
	CameraCaptureNozzle,
	CameraSide,
	NozzleMoveTo,
} from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Image, Radio } from "antd";
import { useState } from "react";

export function TestingCameraNozzle({ ws }: { ws: WebSocketService }) {
	const [nozzleId, $nozzleId] = useState(1);
	const [side, $side] = useState(CameraSide.Back);
	const [loading, $loading] = useState(false);
	const [url, $url] = useState<string>();

	async function submit() {
		try {
			$loading(true);
			const cam = CameraCapture.flash(side);
			const resp = await ws.sendRecv(new CameraCaptureNozzle(nozzleId, cam));
			const image = resp.intoCapturedImage();
			$url(image.public_path);
		} finally {
			$loading(false);
		}
	}

	return (
		<Card title="Nozzles">
			<div className="grid gap-2">
				<Radio.Group
					block
					value={nozzleId}
					optionType="button"
					buttonStyle="solid"
					onChange={(nozzle) => $nozzleId(+nozzle.target.value)}
					options={Array.from({ length: 8 }, (_, i) => ({
						label: i + 1,
						value: i + 1,
					}))}
				/>

				<Radio.Group
					block
					value={side}
					optionType="button"
					buttonStyle="solid"
					onChange={(event) => $side(event.target.value)}
					options={[
						{ label: "Back", value: CameraSide.Back },
						{ label: "Front", value: CameraSide.Front },
					]}
				/>

				<Button className="w-full" onClick={submit}>
					Capture
				</Button>

				{url && (
					<Image
						key={url}
						src={url}
						alt={`Captured nozzle ${nozzleId}`}
						className="aspect-square bg-red-100 flex-1 object-contain"
					/>
				)}
			</div>
		</Card>
	);
}
