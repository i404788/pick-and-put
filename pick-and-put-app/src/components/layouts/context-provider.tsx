"use client";

import { getDatabaseData, setDatabaseData } from "@/lib/database.server";
import { DatabaseContext, useDatabase } from "@/lib/use-database";
import { WebSocketService } from "@/lib/ws.service";
import { Database } from "@/pnp-lib/pick_and_put_lib";
import { Spin } from "antd";
import useMessage from "antd/es/message/useMessage";
import { createContext, useEffect, useState, useTransition } from "react";

export const WsContext = createContext<WebSocketService>(null!);
export const CompDbContext = createContext<DatabaseContext>(null!);

export function ContextProvider(props: { children: React.ReactNode }) {
	const [$msg, ContextHolder] = useMessage();
	const [WsService] = useState(new WebSocketService());
	const database = useDatabase();

	// biome-ignore lint/correctness/useExhaustiveDependencies: No. We do not need an effect dependencies
	useEffect(() => {
		WsService.listenErrors(() => {
			$msg.error(`WebSocket errored`);
		});

		WsService.initialize();
	}, []);

	return (
		<WsContext value={WsService}>
			<CompDbContext value={database}>
				{ContextHolder}

				{database.loading ? (
					<div className="flex h-[90svh] items-center justify-center">
						<Spin className="m-auto" size="large" />
					</div>
				) : (
					props.children
				)}
			</CompDbContext>
		</WsContext>
	);
}
