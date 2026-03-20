require 'json'

package = JSON.parse(File.read(File.join(__dir__, 'package.json')))

Pod::Spec.new do |s|
  s.name         = 'react-native-rnrsa'
  s.version      = package['version']
  s.summary      = package['description']
  s.homepage     = 'https://github.com/user/react-native-rnrsa'
  s.license      = package['license']
  s.author       = 'Author'
  s.platform     = :ios, '13.0'
  s.source       = { :git => '.', :tag => s.version.to_s }

  s.source_files = 'ios/**/*.{h,m,swift}'

  s.vendored_frameworks = 'rust-core/target/RnRsa.xcframework'

  # Expose the generated C header so consuming projects can import it
  # via <react-native-rnrsa/rnrsa.h> in their bridging header
  s.header_dir          = 'react-native-rnrsa'
  s.public_header_files = 'rust-core/target/release/rnrsa.h'
  s.source_files        = 'ios/**/*.{h,m,swift}', 'rust-core/target/release/rnrsa.h'
  s.preserve_paths      = 'rust-core/target/RnRsa.xcframework', 'rust-core/target/release/rnrsa.h'

  s.dependency 'React-Core'

  s.swift_version = '5.0'
end
