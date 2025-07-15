"use client";
import { WebSocketService } from "@/lib/ws.service";
import { NozzleAction, NozzleMoveTo } from "@/pnp-lib/pick_and_put_lib";
import { Button, Card, Radio } from "antd";
import { useState } from "react";

export function TestingNozzles({ ws }: { ws: WebSocketService }) {
	const [nozzleId, setNozzleId] = useState(1);

	function suckStart() {
		const resp = ws.sendRecv(NozzleAction.suck_start(nozzleId));
		console.log(resp);
	}

	function suckStop() {
		const resp = ws.sendRecv(NozzleAction.suck_stop(nozzleId));
		console.log(resp);
	}

	function down() {
		const resp = ws.sendRecv(NozzleMoveTo.down(nozzleId));
		console.log(resp);
	}

	function up() {
		const resp = ws.sendRecv(NozzleMoveTo.up(nozzleId));
		console.log(resp);
	}

	return (
		<Card title="Nozzles">
			<div className="grid gap-2">
				<Radio.Group
					block
					value={nozzleId}
					optionType="button"
					buttonStyle="solid"
					onChange={(nozzle) => setNozzleId(+nozzle.target.value)}
					options={Array.from({ length: 8 }, (_, i) => ({
						label: i + 1,
						value: i + 1,
					}))}
				/>

				<div className="flex gap-2">
					<Button className="w-full" onClick={suckStart}>
						Suck start
					</Button>
					<Button className="w-full" onClick={suckStop}>
						Suck stop
					</Button>
					<Button className="w-full" onMouseDown={down}>
						Nozzle down
					</Button>
					<Button className="w-full" onMouseDown={up}>
						Nozzle up
					</Button>
				</div>
			</div>
		</Card>
	);
}
