import { execFile } from "node:child_process";
import { fileURLToPath } from "node:url";
import { resolve } from "node:path";

// Astro integration that runs the Rust compressor after build completion.
// Notes:
// - Assumes the binary is built already (cargo build --release).
// - Designed to stream compressor logs into Astro output.
// - Keeps options minimal for now; can be extended later.
export default function super_Compressor_Integration({
	b_Enable_Brotli = true,
	b_Enable_Gzip = true,
	b_Enable_Zstd = true,
	worker_Threads = "auto",
	binary_Rel_Path = "super_Compressor/target/release/super_Compressor",
} = {}) {
	return {
		name: "astro-super-compressor",
		hooks: {
			"astro:build:done": async ({ dir, logger }) => {
				const dist_Path = fileURLToPath(dir);
				const binary_Path = resolve(process.cwd(), binary_Rel_Path + (process.platform === "win32" ? ".exe" : ""));

				logger.info(`[super_compressor] Running compression on: ${dist_Path}`);

				const args = [
					"--dir",
					dist_Path,
					...(b_Enable_Brotli ? ["--brotli"] : ["--no-brotli"]),
					...(b_Enable_Gzip ? ["--gzip"] : ["--no-gzip"]),
					...(b_Enable_Zstd ? ["--zstd"] : ["--no-zstd"]),
					"--threads",
					String(worker_Threads),
				];

				return new Promise((resolve_Promise, reject_Promise) => {
					execFile(binary_Path, args, (error, stdout, stderr) => {
						if (stdout?.trim()) {
							logger.info(stdout.trim());
						}
						if (stderr?.trim()) {
							logger.warn(stderr.trim());
						}

						if (error) {
							logger.error(`[super_compressor] Failed: ${error.message}`);
							return reject_Promise(error);
						}

						logger.info("[super_compressor] Completed successfully.");
						resolve_Promise();
					});
				});
			},
		},
	};
}
