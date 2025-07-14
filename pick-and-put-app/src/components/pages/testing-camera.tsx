"use client";
import { saveImage } from "@/lib/image.server";
import { WebSocketService } from "@/lib/ws.service";
import {
	CameraCapture,
	CameraCaptureAllNozzles,
	CameraSide,
} from "@/pnp-lib/pick_and_put_lib";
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

	const [urls, setUrls] = useState<string[]>();
	const [loading, $loading] = useState(false);

	async function capture() {
		try {
			$loading(true);
			const resp = await ws.sendRecv(CameraCapture.flash(side));

			if (resp.type !== "CapturedImage") return void console.error(resp);

			setUrls(resp.png.absolute_path.split("/public/")[1]);
		} finally {
			$loading(false);
		}
	}
	async function captureAll() {
		try {
			$loading(true);
			const arg = new CameraCaptureAllNozzles(
				CameraCapture.flash(CameraSide.Back),
			);
			const resp = await ws.sendRecv(arg);

			if (resp.type !== "CapturedImage") return void console.error(resp);

			const urls = resp;
			setUrls(resp.png.absolute_path.split("/public/")[1]);
		} finally {
			$loading(false);
		}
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
					disabled={loading}
				/>

				<Button
					type="primary"
					className="w-full"
					onClick={capture}
					loading={loading}
				>
					Capture image
				</Button>
				<Button
					type="primary"
					className="w-full"
					onClick={captureAll}
					loading={loading}
				>
					Capture all
				</Button>

				{urls && (
					<div className="flex justify-center">
						<img
							src={urls}
							alt="Captured"
							className="max-w-full max-h-[60vh] object-contain"
						/>
					</div>
				)}
			</div>
		</Card>
	);
}
