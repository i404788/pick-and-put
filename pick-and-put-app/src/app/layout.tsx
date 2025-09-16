"use client";
import "@ant-design/v5-patch-for-react-19";
import { ConfigProvider } from "antd";
import { Geist, Geist_Mono } from "next/font/google";
import Head from "next/head";
import Script from "next/script";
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

export default function MyApp({ children }) {
  return (
    <html lang="en">
      <Script type="module" src="/kicanvas.js" />

      <body>
        <div className={`${geistSans.variable} ${geistMono.variable} antialiased`}>
          <ContextProvider>
            <ConfigProvider form={{}}>
              <RootLayout>{children}</RootLayout>
            </ConfigProvider>
          </ContextProvider>
        </div>
      </body>
    </html>
  );
}
