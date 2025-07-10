import {
	ActiveProgramErrored,
	ActiveProgramPause,
	ActiveProgramSet,
	ActiveProgramStart,
	ActiveProgramStatus,
	ActiveProgramStepOnce,
	Request,
} from "@/pnp-lib/pick_and_put_lib";
import { Button, notification } from "antd";
import { useEffect, useState } from "react";
import { WebSocketService } from "./ws.service";

export function useProgram(ws: WebSocketService) {
	const [api, contextHolder] = notification.useNotification();
	const [program, $program] = useState<{ steps: Request[] }>();
	const [status, $status] = useState<ActiveProgramStatus>();
	const [error, $error] = useState<ActiveProgramErrored>();

	ws.useEffect((msg) => {
		const data = msg.inner;
		if (data.type === "ActiveProgramStatus") {
			$status(data);
		} else if (data.type === "ActiveProgramErrored") {
			$error(data);

			api.error({
				message: "Active Program Error",
				description: data.message,
				duration: 0,
				onClose: () => $error(undefined),
				actions: <Button color="danger">Unpause</Button>,
			});
		} else if (data.type === "ActiveProgramSteps") {
			$program({ steps: data.steps });
		}
	});

	// useEffect(() => {
	//   ws.sendUntagged(new ActiveProgramGetStatus())
	//   ws.sendUntagged(new ActiveProgramGetSteps())
	// })

	return {
		// Must use
		contextHolder,

		program,
		status,
		error,
		start: () => ws.sendUntagged(new ActiveProgramStart()),
		pause: () => ws.sendUntagged(new ActiveProgramPause()),

		stepOnce: () => ws.sendUntagged(new ActiveProgramStepOnce()),

		updateProgram(to: Partial<{ steps: Request[] }>) {
			$program(Object.assign({}, program, to));
		},

		async submitProgram() {
			const program = new ActiveProgramSet(this.program?.steps || []);
			const resp = await ws.sendRecv(program);
			console.log(resp);
		},
	};
}
