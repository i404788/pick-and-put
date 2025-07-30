"use client";
import { Button, Card, Radio } from "antd";
import { useState } from "react";
import { Api, unwrap } from "@/lib/api";

export function TestingNozzles({ api }: { api: Api }) {
	const [id, setNozzleId] = useState(1);

	async function suckStart() {
		api.nozzle_action.mutate(id, "SuckStart").then(unwrap);
	}

	function suckStop() {
		api.nozzle_action.mutate(id, "SuckStop").then(unwrap);
	}

	function down() {
		api.nozzle_move_to.mutate({ id, position: 0 }).then(unwrap);
	}

	function up() {
		api.nozzle_move_to.mutate({ id, position: 2006 }).then(unwrap);
	}

	return (
		<Card title="Nozzles">
			<div className="grid gap-2">
				<Radio.Group
					block
					value={id}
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
