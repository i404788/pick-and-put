import RootLayout from "../components/layouts/layout";

export default function MyApp({ Component, pageProps }) {
	return (
		<RootLayout>
			<Component {...pageProps} />
		</RootLayout>
	);
}
