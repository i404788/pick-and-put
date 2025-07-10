"use client";

import { WebSocketService } from '@/lib/ws.service';
import { Geist, Geist_Mono } from "next/font/google";
import { createContext } from 'react';
import RootLayout from "../components/layouts/layout";

const geistSans = Geist({
	variable: "--font-geist-sans",
	subsets: ["latin"],
});

const geistMono = Geist_Mono({
	variable: "--font-geist-mono",
	subsets: ["latin"],
});

export const WsContext = createContext<WebSocketService>(null!);

export default function MyApp({ Component, pageProps }) {
	return (
		<div className={`${geistSans.variable} ${geistMono.variable} antialiased`}>
			<RootLayout>
				<WsContext.Provider value={new WebSocketService()}>
					<Component {...pageProps} />
				</WsContext.Provider>
			</RootLayout>
		</div>
	);
}
