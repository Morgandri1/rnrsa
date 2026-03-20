"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
const config_plugins_1 = require("expo/config-plugins");
const path = __importStar(require("path"));
const fs = __importStar(require("fs"));
const withRnRsa = (config) => {
    // Set up the iOS bridging header so Swift can see the Rust C exports
    config = withBridgingHeader(config);
    // Ensure the Rust build script runs during pod install
    config = withRustBuildPhase(config);
    return config;
};
/**
 * Ensures the RnRsa-Bridging-Header.h is referenced by the Xcode project.
 * Expo-generated projects use a shared bridging header, so we append our
 * #import to it rather than replacing it.
 */
const withBridgingHeader = (config) => {
    return (0, config_plugins_1.withDangerousMod)(config, [
        'ios',
        async (config) => {
            const projectRoot = config.modRequest.platformProjectRoot;
            const projectName = config.modRequest.projectName;
            // Expo's bridging header lives at <ProjectName>/<ProjectName>-Bridging-Header.h
            const bridgingHeaderPath = path.join(projectRoot, projectName, `${projectName}-Bridging-Header.h`);
            const importLine = '#import <react-native-rnrsa/rnrsa.h>';
            if (fs.existsSync(bridgingHeaderPath)) {
                const contents = fs.readFileSync(bridgingHeaderPath, 'utf-8');
                if (!contents.includes(importLine)) {
                    fs.writeFileSync(bridgingHeaderPath, contents.trimEnd() + '\n' + importLine + '\n');
                }
            }
            else {
                // Create one if it doesn't exist yet
                fs.mkdirSync(path.dirname(bridgingHeaderPath), { recursive: true });
                fs.writeFileSync(bridgingHeaderPath, `//\n//  ${projectName}-Bridging-Header.h\n//\n\n${importLine}\n`);
            }
            return config;
        },
    ]);
};
/**
 * Adds a script build phase to the Xcode project that runs the Rust iOS
 * build if the xcframework doesn't exist yet.
 */
const withRustBuildPhase = (config) => {
    return (0, config_plugins_1.withXcodeProject)(config, async (config) => {
        const project = config.modResults;
        const pkg = require('react-native-rnrsa/package.json');
        const shellScript = `
if [ ! -d "$PODS_ROOT/../../node_modules/react-native-rnrsa/rust-core/target/RnRsa.xcframework" ]; then
  echo "warning: RnRsa xcframework not found. Run build-ios.sh in the react-native-rnrsa/rust-core directory."
fi
`.trim();
        // Avoid duplicating the phase on repeated prebuilds
        const buildPhases = project.hash.project.objects['PBXShellScriptBuildPhase'] || {};
        const alreadyAdded = Object.values(buildPhases).some((phase) => typeof phase === 'object' && phase.name === '"[RnRsa] Check Rust Build"');
        if (!alreadyAdded) {
            const target = project.getFirstTarget();
            project.addBuildPhase([], 'PBXShellScriptBuildPhase', '[RnRsa] Check Rust Build', target.uuid, { shellPath: '/bin/sh', shellScript });
        }
        return config;
    });
};
exports.default = withRnRsa;
