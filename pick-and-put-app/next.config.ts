import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  rewrites: async () => [
    {
      source: "/rpc",
      destination: "http://localhost:9944/rpc",
    },
  ],
};

export default nextConfig;
