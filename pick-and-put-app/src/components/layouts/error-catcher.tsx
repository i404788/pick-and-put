import useMessage from "antd/es/message/useMessage";
import { useEffect } from "react";
import type { PnpError } from "@/bindings";

export function ErrorCatcher(props: { children: React.ReactNode }) {
	const [$msg, ConsumeCtx] = useMessage();

	useEffect(() => {
		function onError(ev: PromiseRejectionEvent) {
			ev.preventDefault();
			const error = ev.reason;
			console.error("Unhandled promise rejection:", error);
			if (error instanceof Error) {
				$msg.error(error.message);
			} else if (isPnpError(error)) {
				const message = "message" in error ? error.message : "";
				$msg.error(`[${error.kind}] ${message}`);
			} else {
				$msg.error("An unexpected error occurred.");
			}
		}
		window.addEventListener("unhandledrejection", onError);
		return () => window.removeEventListener("unhandledrejection", onError);
	}, [$msg]);

	return (
		<>
			{ConsumeCtx}
			{props.children}
		</>
	);
}

function isPnpError(error: any): error is PnpError {
	return error && typeof error === "object" && "kind" in error;
}
