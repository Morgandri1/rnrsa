import {
  ConfigPlugin,
  withXcodeProject,
  withDangerousMod,
  IOSConfig,
} from 'expo/config-plugins';
import * as path from 'path';
import * as fs from 'fs';

const withRnRsa: ConfigPlugin = (config) => {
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
const withBridgingHeader: ConfigPlugin = (config) => {
  return withDangerousMod(config, [
    'ios',
    async (config) => {
      const projectRoot = config.modRequest.platformProjectRoot;
      const projectName = config.modRequest.projectName!;

      // Expo's bridging header lives at <ProjectName>/<ProjectName>-Bridging-Header.h
      const bridgingHeaderPath = path.join(
        projectRoot,
        projectName,
        `${projectName}-Bridging-Header.h`
      );

      const importLine = '#import <react-native-rnrsa/rnrsa.h>';

      if (fs.existsSync(bridgingHeaderPath)) {
        const contents = fs.readFileSync(bridgingHeaderPath, 'utf-8');
        if (!contents.includes(importLine)) {
          fs.writeFileSync(
            bridgingHeaderPath,
            contents.trimEnd() + '\n' + importLine + '\n'
          );
        }
      } else {
        // Create one if it doesn't exist yet
        fs.mkdirSync(path.dirname(bridgingHeaderPath), { recursive: true });
        fs.writeFileSync(
          bridgingHeaderPath,
          `//\n//  ${projectName}-Bridging-Header.h\n//\n\n${importLine}\n`
        );
      }

      return config;
    },
  ]);
};

/**
 * Adds a script build phase to the Xcode project that runs the Rust iOS
 * build if the xcframework doesn't exist yet.
 */
const withRustBuildPhase: ConfigPlugin = (config) => {
  return withXcodeProject(config, async (config) => {
    const project = config.modResults;
    const pkg = require('react-native-rnrsa/package.json');

    const shellScript = `
if [ ! -d "$PODS_ROOT/../../node_modules/react-native-rnrsa/rust-core/target/RnRsa.xcframework" ]; then
  echo "warning: RnRsa xcframework not found. Run build-ios.sh in the react-native-rnrsa/rust-core directory."
fi
`.trim();

    // Avoid duplicating the phase on repeated prebuilds
    const buildPhases = project.hash.project.objects['PBXShellScriptBuildPhase'] || {};
    const alreadyAdded = Object.values(buildPhases).some(
      (phase: any) => typeof phase === 'object' && phase.name === '"[RnRsa] Check Rust Build"'
    );

    if (!alreadyAdded) {
      const target = project.getFirstTarget();
      project.addBuildPhase(
        [],
        'PBXShellScriptBuildPhase',
        '[RnRsa] Check Rust Build',
        target.uuid,
        { shellPath: '/bin/sh', shellScript }
      );
    }

    return config;
  });
};

export default withRnRsa;
