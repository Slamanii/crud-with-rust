import type { Config } from "jest";

const config: Config = {
  preset: "./jest.preset.ts",
  testMatch: ["<rootDir>/anchor/tests/**/*.spec.ts"],
  testPathIgnorePatterns: ["/node_modules/", "/dist/"],
};

export default config;