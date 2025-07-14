"use client";
import { saveImage } from "@/lib/image.server";
import { WebSocketService } from "@/lib/ws.service";
import { CameraCapture, CameraSide } from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Radio } from "antd";
import { useState } from "react";

export function TestingCamera({ ws }: { ws: WebSocketService }) {
	const [side, setSide] = useState(1);
	const sides = [
		{ label: "Back", value: CameraSide.Back },
		{ label: "Front", value: CameraSide.Front },
		{ label: "Left", value: CameraSide.Left },
		{ label: "Right", value: CameraSide.Right },
	];

	const [png, setPng] = useState<string>();

	async function capture() {
		const resp = await ws.sendRecv(CameraCapture.flash(side));
		if (resp.type !== "CapturedImage") return void console.error(resp);

		const { path } = await saveImage(resp.png, "temp");
		setPng(path);
	}

	return (
		<Card title="Cameras">
			<div className="grid gap-2">
				<Radio.Group
					block
					value={side}
					optionType="button"
					buttonStyle="solid"
					onChange={(event) => setSide(event.target.value)}
					options={sides}
				/>

				<Button type="primary" className="w-full" onClick={capture}>
					Capture image
				</Button>
			</div>

			{png && (
				<div className="flex justify-center">
					<img
						src={png}
						alt="Captured"
						className="max-w-full max-h-[60vh] object-contain"
					/>
				</div>
			)}
		</Card>
	);
}
