"use client";

import { getDatabaseData, setDatabaseData } from "@/lib/database.server";
import { DatabaseContext, useDatabase } from "@/lib/use-database";
import { WebSocketService } from "@/lib/ws.service";
import { Database } from "@/pnp-lib/pick_and_put_lib";
import { Spin } from "antd";
import { MessageType } from "antd/es/message/interface";
import useMessage from "antd/es/message/useMessage";
import { createContext, useEffect, useState, useTransition } from "react";

export const WsContext = createContext<WebSocketService>(null!);
export const CompDbContext = createContext<DatabaseContext>(null!);

const WS_MSG_KEY = "$ws-message";

export function ContextProvider(props: { children: React.ReactNode }) {
	const [WsService] = useState(new WebSocketService());
	const database = useDatabase();

	// biome-ignore lint/correctness/useExhaustiveDependencies: No. We do not need an effect dependencies
	useEffect(() => WsService.initialize(), []);

	return (
		<WsContext value={WsService}>
			<CompDbContext value={database}>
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
