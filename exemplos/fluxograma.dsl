# Prancha 01 — fluxograma
tipo: fluxograma
titulo: Revisão da prancha
no A inicio "Receber o texto"
no B processo "Traçar o diagrama"
no C decisao "Está legível?"
no D documento "Prancha em SVG"
no E fim "Entregar"
A -> B
B -> C
C -> D : sim
C -> B : não, refazer
D -> E
