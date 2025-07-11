"use client";

import { WebSocketService } from "@/lib/ws.service";
import { ComponentsDatabase } from "@/pnp-lib/pick_and_put_lib";
import { createContext, use, useEffect, useTransition } from "react";

export const WsContext = createContext<WebSocketService>(null!);
export const CompDbContext = createContext<ComponentsDatabase>(null!);

export function ContextProvider(props: { children: React.ReactNode }) {
	const WsService = new WebSocketService();
	const CompDb = new ComponentsDatabase();

	use(fetch(""));

	return (
		<WsContext.Provider value={WsService}>
			<CompDbContext.Provider value={CompDb}>
				{/* Comps */}
				{props.children}
			</CompDbContext.Provider>
		</WsContext.Provider>
	);
}
