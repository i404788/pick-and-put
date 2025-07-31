"use client";
import { Button, Card, Radio, Slider } from "antd";
import { useEffect, useState } from "react";
import { type Api, unwrap } from "@/lib/api";
import { debounce } from "@/lib/debounce";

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

	const [degrees, $degrees] = useState(0);
	async function rotate() {
		await api.nozzle_rotate.query({ id, degrees }).then(unwrap);
	}
	const run = debounce(rotate, 1000);
	useEffect(() => {
		run();
	}, [degrees]);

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
					<Button className="w-full" onMouseDown={rotate}>
						Rotate
					</Button>
				</div>

				<Slider max={360} min={0} value={degrees} onChange={$degrees} />
			</div>
		</Card>
	);
}
