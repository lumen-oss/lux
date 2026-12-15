package = "custom-package"

build = {
  platforms = {
    unix = {
      modules = {
        plattest = { libraries = { "m" } },
      },
    },
  },
}
