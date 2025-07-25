"use client";
import { Api } from '@/lib/api';
import { Button, Card, Divider, Radio } from "antd";
import { useState } from "react";

export function TestingConveyor({ api }: { api: Api }) {
	const [trackId, $trackId] = useState(1);

	function move() {
		api.conveyor_move.mutate({
			track: trackId,
			board_size: 300,
		})
	}

	function raise() {
		api.conveyor_action.mutate('Raise')
	}

	function lower() {
		api.conveyor_action.mutate('Lower')
	}

	function unblock() {
		api.conveyor_action.mutate('Unblock')
	}

	function block() {
		api.conveyor_action.mutate('Block')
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
