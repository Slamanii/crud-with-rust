import type { Config } from "jest";

const config: Config = {
  preset: "<rootDir>/jest.preset.ts",  // Reference preset in root
  testMatch: ["<rootDir>/anchor/tests/**/*.ts"],  // Target anchor test files
};

export default config;