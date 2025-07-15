"use client";

import { WsContext } from "@/components/layouts/context-provider";
import {
	CameraCapture,
	HeadGetPosition,
	HeadMoveTo,
	CameraSide as Side,
} from "@/pnp-lib/pick_and_put_lib";
import {
	ArrowDownOutlined,
	ArrowLeftOutlined,
	ArrowRightOutlined,
	ArrowUpOutlined,
	CameraOutlined,
	ThunderboltOutlined,
} from "@ant-design/icons";
import { Button, Card, Form, Image, InputNumber, Statistic } from "antd";
import FormItem from "antd/es/form/FormItem";
import InternalPreviewGroup from "antd/es/image/PreviewGroup";
import { useContext, useEffect, useState } from "react";

type FieldType = {
	x?: number;
	y?: number;
};

export default function TestingGamepad() {
	"use client";

	const ws = useContext(WsContext);
	const [moving, $moving] = useState(false);
	const [lastPos, $lastPos] = useState({
		x: 300,
		y: 300,
	});

	const [delta, $delta] = useState(1);
	const [keysDown, $keysDown] = useState({
		up: false,
		down: false,
		left: false,
		right: false,
		space: false,
	});

	const [flash, $flash] = useState({
		outer: true,
		middle: true,
		inner: true,
	});
	const [captureSide, $sides] = useState({
		[Side.Left]: true,
		[Side.Back]: true,
		[Side.Front]: true,
		[Side.Right]: true,
	});

	const [capturing, $capturing] = useState(false);
	const [imageUrls, $images] = useState<string[]>([]);

	ws.useEffect((msg) => {
		if (msg.type === "Errored") {
			const error = msg.intoErrored();
			console.error("Received error:", error.message);
		} else if (msg.type === "HeadPosition") {
			const pos = msg.intoHeadPosition();
			$lastPos({
				x: pos.current_x,
				y: pos.current_y,
			});
		}
	});

	async function moveTo(x: number, y: number) {
		try {
			if (moving) return;
			$moving(true);
			await ws.sendRecv(new HeadMoveTo(x, y));
			await captureImages();
		} finally {
			$moving(false);
		}
	}

	function addPosition(to: "x" | "y", value: number) {
		let x = lastPos.x;
		let y = lastPos.y;
		if (to === "x") {
			x += delta * value;
		} else {
			y += delta * value;
		}

		moveTo(x, y);
	}

	async function captureImages() {
		if (capturing) return;
		const images = [];
		try {
			$capturing(true);
			for (const sside in captureSide) {
				const side = sside as unknown as Side;
				if (!captureSide[side]) return;
				console.log("Capturing", side);

				const capture = CameraCapture.flash(side);
				capture.flash_outer = flash.outer;
				capture.flash_middle = flash.middle;
				capture.flash_inner = flash.inner;

				const resp = await ws.sendRecv(capture);
				const image = resp.intoCapturedImage();
				images.push(image.public_path);
			}
		} finally {
			$images(images);
			$capturing(false);
		}
	}

	function createEvent(isDown: boolean) {
		return (event: KeyboardEvent) => {
			if (event.key === "Shift") {
				$keysDown((prev) => ({ ...prev, shift: isDown }));
				if (isDown) $delta((d) => Math.min(d * 10, 100));
				event.preventDefault();
			} else if (event.key === "Control") {
				$keysDown((prev) => ({ ...prev, control: isDown }));
				if (isDown) $delta((d) => Math.max(d * 0.1, 0.1));
				event.preventDefault();
			} else if (event.key === "ArrowUp") {
				$keysDown((prev) => ({ ...prev, up: isDown }));
				if (isDown) addPosition("y", 1);
				event.preventDefault();
			} else if (event.key === "ArrowDown") {
				$keysDown((prev) => ({ ...prev, down: isDown }));
				if (isDown) addPosition("y", -1);
				event.preventDefault();
			} else if (event.key === "ArrowLeft") {
				$keysDown((prev) => ({ ...prev, left: isDown }));
				if (isDown) addPosition("x", -1);
				event.preventDefault();
			} else if (event.key === "ArrowRight") {
				$keysDown((prev) => ({ ...prev, right: isDown }));
				if (isDown) addPosition("x", 1);
				event.preventDefault();
			} else if (event.key === " ") {
				$keysDown((prev) => ({ ...prev, space: isDown }));
				if (isDown) captureImages();
				event.preventDefault();
			}
		};
	}

	useEffect(() => {
		const keydown = createEvent(true);
		const keyup = createEvent(false);

		window.addEventListener("keydown", keydown);
		window.addEventListener("keyup", keyup);

		return () => {
			window.removeEventListener("keydown", keydown);
			window.removeEventListener("keyup", keyup);
		};
	}, [capturing, lastPos, keysDown, moving, captureSide]);

	useEffect(() => {
		ws.sendUntagged(new HeadGetPosition());
	}, []);

	return (
		<div className="grid grid-cols-4 gap-4 max-w-7xl mx-auto">
			<Card title="Gamepad Testing" className="col-span-3">
				<div className="flex gap-4">
					<div className="mr-4">
						<Form
							name="basic"
							labelCol={{ span: 8 }}
							wrapperCol={{ span: 16 }}
							style={{ maxWidth: 600 }}
							initialValues={{ x: lastPos.x, y: lastPos.y }}
							onFinish={(pos) => moveTo(pos.x, pos.y)}
							enterKeyHint="send"
							autoComplete="off"
						>
							<FormItem<FieldType> label="X" name="x">
								<InputNumber />
							</FormItem>

							<FormItem<FieldType> label="Y" name="y">
								<InputNumber />
							</FormItem>

							<FormItem label={null}>
								<Button type="primary" htmlType="submit">
									Submit
								</Button>
							</FormItem>
						</Form>
					</div>

					<div className="grid grid-cols-4 gap-4 w-auto">
						<div></div>
						<Button
							color={keysDown.up ? "primary" : "default"}
							onClick={() => addPosition("y", 1)}
							variant="filled"
						>
							<ArrowUpOutlined />
						</Button>
						<div className="col-span-2"></div>

						<Button
							color={keysDown.left ? "primary" : "default"}
							onClick={() => addPosition("x", -1)}
							variant="filled"
						>
							<ArrowLeftOutlined />
						</Button>
						<Button
							color={keysDown.down ? "primary" : "default"}
							onClick={() => addPosition("y", -1)}
							variant="filled"
						>
							<ArrowDownOutlined />
						</Button>
						<Button
							color={keysDown.right ? "primary" : "default"}
							onClick={() => addPosition("x", 1)}
							variant="filled"
						>
							<ArrowRightOutlined />
						</Button>
						<div></div>

						<Button
							color={delta === 100 ? "primary" : "default"}
							onClick={() => $delta(100)}
							variant="filled"
						>
							<pre className="opacity-66">100</pre>
						</Button>
						<Button
							color={delta === 10 ? "primary" : "default"}
							onClick={() => $delta(10)}
							variant="filled"
						>
							<pre className="opacity-66">10</pre>
						</Button>
						<Button
							color={delta === 1 ? "primary" : "default"}
							onClick={() => $delta(1)}
							variant="filled"
						>
							<pre className="opacity-66">1</pre>
						</Button>
						<Button
							color={delta === 0.1 ? "primary" : "default"}
							onClick={() => $delta(0.1)}
							variant="filled"
						>
							<pre className="opacity-66">.1</pre>
						</Button>
					</div>

					<div className="flex-1"></div>

					<div className="grid grid-cols-4 gap-4 w-auto">
						<Button type="text" disabled icon={<ThunderboltOutlined />}>
							Flash
						</Button>
						<Button
							color="primary"
							variant={flash.inner ? "filled" : "dashed"}
							onClick={() =>
								$flash((prev) => ({ ...flash, inner: !prev.inner }))
							}
						>
							Inner
						</Button>
						<Button
							color="primary"
							variant={flash.middle ? "filled" : "dashed"}
							onClick={() =>
								$flash((prev) => ({ ...flash, middle: !prev.middle }))
							}
						>
							Middle
						</Button>
						<Button
							color="primary"
							variant={flash.outer ? "filled" : "dashed"}
							onClick={() =>
								$flash((prev) => ({ ...flash, outer: !prev.outer }))
							}
						>
							Outer
						</Button>

						<Button
							color="primary"
							variant={captureSide[Side.Left] ? "filled" : "dashed"}
							onClick={() =>
								$sides((prev) => ({
									...prev,
									[Side.Left]: !prev[Side.Left],
								}))
							}
						>
							Left
						</Button>
						<Button
							color="primary"
							variant={captureSide[Side.Back] ? "filled" : "dashed"}
							onClick={() =>
								$sides((prev) => ({
									...prev,
									[Side.Back]: !prev[Side.Back],
								}))
							}
						>
							Back
						</Button>
						<Button
							color="primary"
							variant={captureSide[Side.Front] ? "filled" : "dashed"}
							onClick={() =>
								$sides((prev) => ({
									...prev,
									[Side.Front]: !prev[Side.Front],
								}))
							}
						>
							Front
						</Button>
						<Button
							color="primary"
							variant={captureSide[Side.Right] ? "filled" : "dashed"}
							onClick={() =>
								$sides((prev) => ({
									...prev,
									[Side.Right]: !prev[Side.Right],
								}))
							}
						>
							Right
						</Button>
						<Button
							icon={<CameraOutlined />}
							color={keysDown.space ? "primary" : "default"}
							loading={capturing}
							onClick={captureImages}
							className="col-span-4"
							variant="filled"
						>
							Capture sides <pre className="opacity-33">(space)</pre>
						</Button>
					</div>
				</div>
			</Card>

			<Card className="col-span-1">
				<Statistic title="X" value={lastPos.x.toFixed(2)} />
				<Statistic title="Y" value={lastPos.y.toFixed(2)} />
			</Card>

			<div className="flex justify-stretch gap-4 col-span-4">
				<InternalPreviewGroup>
					{imageUrls?.map((url, index) => (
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
	);
}
