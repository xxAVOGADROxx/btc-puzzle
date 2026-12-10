# Exportar el diario completo (todos los capítulos en orden) con pandoc.
#   make html   -> build/diario.html  (sólo pandoc; fórmulas en MathML, se ven en cualquier navegador)
#   make tex    -> build/diario.tex   (LaTeX para editar o compilar con tu propia plantilla)
#   make pdf    -> build/diario.pdf   (pandoc + typst)
#   make build/03-curvas-elipticas.pdf   (un solo capítulo; también .html / .tex)

CAPS   := $(sort $(wildcard journal/[0-9]*.md))
PANDOC := pandoc --from markdown+tex_math_dollars -M lang=es --resource-path=journal
META   := -M title="btc-puzzle: diario" --toc

.PHONY: html tex pdf clean
html: build/diario.html
tex:  build/diario.tex
pdf:  build/diario.pdf

build:
	mkdir -p build

build/diario.html: $(CAPS) | build
	$(PANDOC) $(META) -s --mathml $(CAPS) -o $@
build/diario.tex: $(CAPS) | build
	$(PANDOC) $(META) -s $(CAPS) -o $@
build/diario.pdf: $(CAPS) | build
	$(PANDOC) $(META) --pdf-engine=typst $(CAPS) -o $@

build/%.html: journal/%.md | build
	$(PANDOC) -s --mathml $< -o $@
build/%.tex: journal/%.md | build
	$(PANDOC) -s $< -o $@
build/%.pdf: journal/%.md | build
	$(PANDOC) --pdf-engine=typst $< -o $@

clean:
	rm -rf build
