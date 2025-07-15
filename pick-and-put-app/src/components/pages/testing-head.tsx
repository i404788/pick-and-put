"use client";
import { WebSocketService } from "@/lib/ws.service";
import { HeadGetPosition, HeadMoveTo } from "@/pnp-lib/pick_and_put_lib";
import { AimOutlined, CameraFilled } from "@ant-design/icons";
import { Button, Card, InputNumber, Radio } from "antd";
import { useEffect, useState } from "react";

type Align = "center" | "camleft" | "camright" | number;
export function TestingHead({ ws }: { ws: WebSocketService }) {
	const [x, $x] = useState<number>();
	const [y, $y] = useState<number>();
	const [current_x, $current_x] = useState<number>();
	const [current_y, $current_y] = useState<number>();

	const [align, $align] = useState<Align>("center");

	ws.useEffect((msg) => {
		if (msg.type !== "HeadPosition") return;
		const pos = msg.intoHeadPosition();
		if (!x || !y) {
			$x(Math.round(pos.current_x));
			$y(Math.round(pos.current_y));
		}
		$current_x(Math.round(pos.current_x * 1000) / 1000);
		$current_y(Math.round(pos.current_y * 1000) / 1000);
	});

	useEffect(() => {
		if (typeof window === "undefined") {
			return;
		}

		ws.sendUntagged(new HeadGetPosition());
	}, [ws.sendRecv]);

	function move() {
		let args = new HeadMoveTo(x, y);
		if (align === "camleft") {
			args = args.with_camera_left();
		} else if (align === "camright") {
			args = args.with_camera_right();
		} else if (typeof align === "number") {
			args = args.with_nozzle(align);
		}

		const resp = ws.sendRecv(args);
		console.log(resp);
	}

	return (
		<Card title="Head">
			<div className="grid gap-2">
				<Radio.Group
					block
					size="small"
					value={align}
					optionType="button"
					buttonStyle="solid"
					onChange={(nozzle) => $align(nozzle.target.value)}
					options={[
						{
							label: <CameraFilled />,
							value: "camleft",
						},
						...Array.from({ length: 4 }, (_, i) => ({
							label: i + 1,
							value: i + 1,
						})),
						{
							label: <AimOutlined />,
							value: "center",
						},
						...Array.from({ length: 4 }, (_, i) => ({
							label: i + 5,
							value: i + 5,
						})),
						{
							label: <CameraFilled />,
							value: "camright",
						},
					]}
				/>

				<InputNumber
					addonBefore="x"
					addonAfter={current_x}
					onChange={(x) => $x(x ?? 0)}
					value={x}
				/>

				<InputNumber
					addonBefore="y"
					addonAfter={current_y}
					onChange={(y) => $y(y ?? 0)}
					value={y}
				/>

				<Button type="primary" className="w-full" onClick={move}>
					Test movement
				</Button>
			</div>
		</Card>
	);
}
