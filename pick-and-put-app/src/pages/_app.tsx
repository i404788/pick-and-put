import { Geist, Geist_Mono } from "next/font/google";
import { ContextProvider } from "../components/layouts/context-provider";
import RootLayout from "../components/layouts/layout";

const geistSans = Geist({
	variable: "--font-geist-sans",
	subsets: ["latin"],
});

const geistMono = Geist_Mono({
	variable: "--font-geist-mono",
	subsets: ["latin"],
});

export default function MyApp({ Component, pageProps }) {
	return (
		<div className={`${geistSans.variable} ${geistMono.variable} antialiased`}>
			<RootLayout>
				<ContextProvider>
					<Component {...pageProps} />
				</ContextProvider>
			</RootLayout>
		</div>
	);
}
