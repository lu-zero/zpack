project('zpack', 'c',
  version: '1.0.0',
  default_options: ['warning_level=3', 'c_std=c89']
)

# Dependencies
m_dep = meson.get_compiler('c').find_library('m', required: true)

# Assembly files for stubs - compile with nasm
nasm = find_program('nasm', required: true)
xxd = find_program('xxd', required: true)

# Build stub.com from stub.asm
stub_com = custom_target('stub.com',
  input: 'src/stub.asm',
  output: 'stub.com',
  command: [nasm, '-werror', '-o', '@OUTPUT@', '@INPUT@'],
  build_by_default: true
)

# Build logo.com from logo.asm
logo_com = custom_target('logo.com',
  input: 'src/logo.asm',
  output: 'logo.com',
  command: [nasm, '-werror', '-o', '@OUTPUT@', '@INPUT@'],
  build_by_default: true
)

# Generate stubs.h from stub.com using the helper script
stubs_h_gen = custom_target('stubs.h',
  input: stub_com,
  output: 'stubs.h',
  command: ['sh', files('gen_stubs.sh'), '@INPUT@', '@OUTPUT@'],
  build_by_default: true
)

# Dependency to ensure stubs.h is available and its directory is in include path
stubs_dep = declare_dependency(
  sources: stubs_h_gen,
  include_directories: include_directories('.')
)

# Source files
zpack_sources = [
  'src/zpack.c',
  'src/encode.c',
  'src/decode.c',
  'src/io.c',
  'src/internal.c'
]

# Compiler flags
add_project_arguments('-Wno-overlength-strings', language: 'c')
add_project_arguments('-Wno-declaration-after-statement', language: 'c')
add_project_arguments('-Wno-sign-compare', language: 'c')
add_project_arguments('-Werror', language: 'c')

# Build the zpack executable
# Include builddir first, then src - this ensures builddir/stubs.h is found before any stale src/stubs.h
zpack_exe = executable('zpack',
  zpack_sources,
  dependencies: [m_dep, stubs_dep],
  c_args: ['-O2'],
  include_directories: [include_directories('.'), include_directories('src')],
  install: true
)
