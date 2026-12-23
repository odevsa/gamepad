# Gamepad - Makefile wrapper forwarding to just (https://github.com/casey/just).
# All canonical tasks are defined in the justfile.

.PHONY: default
default:
	@just

ifeq (version,$(firstword $(MAKECMDGOALS)))
  VERSION_ARG := $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS))
  $(eval $(VERSION_ARG):;@:)
endif

ifeq (release,$(firstword $(MAKECMDGOALS)))
  RELEASE_ARG := $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS))
  $(eval $(RELEASE_ARG):;@:)
endif

ifeq (icons,$(firstword $(MAKECMDGOALS)))
  ICONS_ARG := $(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS))
  $(eval $(ICONS_ARG):;@:)
endif

version:
	@just version $(VERSION_ARG)

release:
	@just release $(RELEASE_ARG)

icons:
	@just icons $(if $(ICONS_ARG),$(ICONS_ARG),all)

%:
	@just "$@"
