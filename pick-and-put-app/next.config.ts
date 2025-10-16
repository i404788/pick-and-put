import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  rewrites: async () => [
    {
      source: "/rpc",
      destination: "http://192.168.3.168:9944/rpc",
    },
    {
      source: "/files/:path*",
      destination: "http://192.168.3.168:9944/files/:path*",
    },
    {
      source: "/upload/:path*",
      destination: "http://192.168.3.168:9944/upload/:path*",
    },
  ],
};

export default nextConfig;
