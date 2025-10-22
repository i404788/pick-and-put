import { access, symlink } from "fs/promises";
import type { NextConfig } from "next";
import { join } from "path";

const nextConfig: NextConfig = {
  output: 'standalone',

  webpack(config, { isServer, dev }) {
    // Use the client static directory in the server bundle and prod mode
    // Fixes `Error occurred prerendering page "/"`
    config.output.webassemblyModuleFilename =
      isServer && !dev
        ? "../static/wasm/[modulehash].wasm"
        : "static/wasm/[modulehash].wasm";

    config.plugins.push(
      new (class {
        apply(compiler) {
          compiler.hooks.afterEmit.tapPromise(
            'SymlinkWebpackPlugin',
            async (compiler) => {
              if (isServer) {
                const from = join(compiler.options.output.path, '../static');
                const to = join(compiler.options.output.path, 'static');

                try {
                  await access(from);
                  console.log(`${from} already exists`);
                  return;
                } catch (error) {
                  if (error.code === 'ENOENT') {
                    // No link exists
                  } else {
                    throw error;
                  }
                }

                await symlink(to, from, 'junction');
                console.log(`created symlink ${from} -> ${to}`);
              }
            },
          );
        }
      })(),
    );

    // Since Webpack 5 doesn't enable WebAssembly by default, we should do it manually
    config.experiments = { ...config.experiments, asyncWebAssembly: true };

    return config;
  },

  typescript: {
    ignoreBuildErrors: true
  },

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
