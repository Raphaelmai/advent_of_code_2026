which ?= all
DAYS  := $(shell seq 1 12)

.PHONY: run clean
run:
ifeq ($(which),all)
	@for i in $(DAYS); do \
		rustc day_$$i/day_$$i.rs -o day_$$i/day_$$i || exit 1; \
	done
else
	rustc day_$(which)/day_$(which).rs -o day_$(which)/day_$(which)
endif

clean:
ifeq ($(which),all)
	@for i in $(DAYS); do \
		rm -f day_$$i/day_$$i; \
	done
else
	rm -f day_$(which)/day_$(which)
endif
