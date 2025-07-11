"use client";
import { WebSocketService } from "@/lib/ws.service";
import { CameraSide, NozzleAction } from "@/pnp-lib/pick_and_put_lib";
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

	function capture() {
		const resp = ws.sendRecv(NozzleAction.suck_start(side));
		console.log(resp);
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
		</Card>
	);
}
