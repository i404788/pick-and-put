"use client";
import { WebSocketService } from "@/lib/ws.service";
import { ConveyorAction, ConveyorMove } from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Divider, Radio } from "antd";
import { useState } from "react";

export function TestingConveyor({ ws }: { ws: WebSocketService }) {
	const [trackId, $trackId] = useState(1);

	function move() {
		const resp = ws.sendRecv(new ConveyorMove(trackId, 300, 3));
		console.log(resp);
	}

	function raise() {
		const resp = ws.sendRecv(ConveyorAction.raise());
		console.log(resp);
	}

	function lower() {
		const resp = ws.sendRecv(ConveyorAction.lower());
		console.log(resp);
	}

	function unblock() {
		const resp = ws.sendRecv(ConveyorAction.unblock());
		console.log(resp);
	}

	function block() {
		const resp = ws.sendRecv(ConveyorAction.block());
		console.log(resp);
	}

	return (
		<Card title="Conveyor">
			<div className="grid gap-2">
				<div className="flex gap-2">
					<Radio.Group
						block
						className="flex-1"
						value={trackId}
						optionType="button"
						buttonStyle="solid"
						onChange={(ev) => $trackId(+ev.target.value)}
						options={Array.from({ length: 3 }, (_, i) => ({
							label: i + 1,
							value: i + 1,
						}))}
					/>

					<Button className="flex-1" onClick={move}>
						Move
					</Button>
				</div>

				<Divider size="small" />

				<div className="flex gap-2 items-center">
					Middle track:
					<Button onMouseDown={raise} onMouseUp={lower}>
						Raise
					</Button>
					<Button onMouseDown={block} onMouseUp={unblock}>
						Block
					</Button>
				</div>
			</div>
		</Card>
	);
}
