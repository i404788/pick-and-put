"use client";
import { WebSocketService } from "@/lib/ws.service";
import { HeadMoveTo } from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, InputNumber } from "antd";
import { useState } from "react";

export function TestingHead({ ws }: { ws: WebSocketService }) {
	const [x, $x] = useState(300);
	const [y, $y] = useState(300);

	function move() {
		const resp = ws.sendRecv(new HeadMoveTo(x, y));
		console.log(resp);
	}

	return (
		<Card title="Head">
			<div className="grid gap-2">
				<InputNumber
					addonBefore="x"
					onChange={(x) => $x(x ?? 0)}
					value={x}
					max={600}
					min={0}
				/>
				<InputNumber
					addonBefore="y"
					onChange={(y) => $y(y ?? 0)}
					value={y}
					max={515}
					min={0}
				/>
				<Button type="primary" className="w-full" onClick={move}>
					Test movement
				</Button>
			</div>
		</Card>
	);
}
