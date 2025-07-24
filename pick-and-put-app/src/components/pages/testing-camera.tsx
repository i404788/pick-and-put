"use client";
import { getCapturedImageUrl } from "@/lib/captured-image-url";
import { WebSocketService } from "@/lib/ws.service";
import {
	CameraCapture,
	CameraCaptureAllNozzles,
	CameraSide,
} from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Checkbox, Image, Radio } from "antd";
import InternalPreviewGroup from "antd/es/image/PreviewGroup";
import { useState } from "react";

export function TestingCamera({ ws }: { ws: WebSocketService }) {
	const [side, setSide] = useState(CameraSide.Back);
	const sides = [
		{ label: "Back", value: CameraSide.Back },
		{ label: "Front", value: CameraSide.Front },
		{ label: "Left", value: CameraSide.Left },
		{ label: "Right", value: CameraSide.Right },
	];

	const [images, $images] = useState<string[]>();
	const [loading, $loading] = useState(false);

	const [flash, $flash] = useState({
		outer: true,
		middle: true,
		inner: true,
	});
	function args() {
		const args = CameraCapture.no_flash(side);
		args.flash_outer = flash.outer;
		args.flash_middle = flash.middle;
		args.flash_inner = flash.inner;
		return args;
	}

	async function capture() {
		try {
			$loading(true);
			const resp = await ws.sendRecv(args());
			const url = getCapturedImageUrl(resp);
			$images([url]);
		} finally {
			$loading(false);
		}
	}
	async function captureAll() {
		try {
			$loading(true);
			const arg = new CameraCaptureAllNozzles(args());
			const resp = await ws.sendRecv(arg);
			const image = resp.intoCapturedNozzles();
			const files = image.all_nozzles();

			$images(files.map(getCapturedImageUrl));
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

				<Checkbox
					checked={flash.outer}
					onChange={(val) => $flash({ ...flash, outer: val.target.checked })}
				>
					Flash outer
				</Checkbox>
				<Checkbox
					checked={flash.middle}
					onChange={(val) => $flash({ ...flash, middle: val.target.checked })}
				>
					Flash middle
				</Checkbox>
				<Checkbox
					checked={flash.inner}
					onChange={(val) => $flash({ ...flash, inner: val.target.checked })}
				>
					Flash inner
				</Checkbox>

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
					disabled={side !== CameraSide.Back && side !== CameraSide.Front}
				>
					Capture all nozzles
				</Button>

				<div className="flex justify-center gap-1">
					<InternalPreviewGroup>
						{images?.map((url, index) => (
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
