import { Button, Card, InputNumber, Radio } from "antd";
import { useState } from "react";
import { CameraCapture, CameraSide } from '../pnp-lib';

export default function TestingPage() {
	const [moveArgs, $args] = useState({ x: 0, y: 0 });
	const [nozzleArgs, $nozzle] = useState({ nozzle: 1 });

	function capture() {
		let serialzied = CameraCapture.flash(CameraSide.Back).serialize();
		console.log(serialzied);
	}

	return (
		<div className="grid grid-cols-3 gap-4">
			<Card title="Movement">
				<div className="grid gap-2">
					<InputNumber
						addonBefore="x"
						onChange={(x) => $args({ ...moveArgs, x: x ?? 0 })}
						value={moveArgs.x}
						max={600}
						min={0}
					/>
					<InputNumber
						addonBefore="y"
						onChange={(y) => $args({ ...moveArgs, y: y ?? 0 })}
						value={moveArgs.y}
						max={515}
						min={0}
					/>
					<Button type="primary" className="w-full" onClick={capture}>
						Test movement
					</Button>
				</div>
			</Card>

			<Card title="Nozzles">
				<div className="grid gap-2">
					<Radio.Group
						block
						value={nozzleArgs.nozzle}
						optionType="button"
						buttonStyle="solid"
						onChange={(nozzle) =>
							$nozzle({ ...nozzleArgs, nozzle: +nozzle.target.value })
						}
						options={Array.from({ length: 8 }, (_, i) => ({
							label: i + 1,
							value: i + 1,
						}))}
					/>

					<Button type="primary" className="w-full">
						Test nozzle
					</Button>
				</div>
			</Card>
		</div>
	);
}
