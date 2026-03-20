module.exports = {
  dependency: {
    platforms: {
      ios: {
        podspecPath: './react-native-rnrsa.podspec',
      },
      android: {
        sourceDir: './android',
        packageImportPath: 'import com.rnrsa.RnRsaPackage;',
        packageInstance: 'new RnRsaPackage()',
      },
    },
  },
};
