"use client";
import { saveImage } from "@/lib/image.server";
import { WebSocketService } from "@/lib/ws.service";
import {
	CameraCapture,
	CameraCaptureAllNozzles,
	CameraSide,
} from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Image, Radio } from "antd";
import InternalPreviewGroup from "antd/es/image/PreviewGroup";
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
			const image = resp.intoCapturedImage();

			setUrls([image.public_path]);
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
			const image = resp.intoCapturedNozzles();
			const files = image.all_nozzles();

			setUrls(files.map((file) => file.public_path));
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

				<div className="flex justify-center gap-1">
					<InternalPreviewGroup>
						{urls?.map((url, index) => (
							<Image
								key={url}
								src={url}
								alt={`Captured nozzle ${index + 1}`}
								className="aspect-square bg-red-100 flex-1 object-contain"
							/>
						))}
					</InternalPreviewGroup>
				</div>
			</div>
		</Card>
	);
}
