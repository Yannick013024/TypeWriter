#import "@local/typewriter-chicago:1.0.0": chicago, illustration

#show: chicago.with(
  variant: "thesis",
  title: [Titel van je scriptie],
  subtitle: [Een ondertitel, als je die wilt],
  author: [Je naam],
  student-number: [s1234567],
  // Schrijf je in het Engels? Voeg dan toe: lang: "en"
)

= Inleiding

Elk hoofdstuk begint op een nieuwe pagina. Een verwijzing bestaat uit de naam
van de bron in `references.bib` en eventueel de pagina's @pollan[99-100].

== Vraagstelling

Paragrafen zijn genummerd en staan in de inhoudsopgave.#footnote[Een voetnoot
telt mee als tekst.]

=== Deelvraag

Een kop van het derde niveau is cursief en heeft geen nummer.

= Theorie

Je kunt de auteur ook in de zin noemen: volgens
#cite(<kossinets>, form: "prose", supplement: [411]) zoeken mensen elkaar op.

#illustration(kind: "box", title: [Werkwijze], source: [@pollan[99]])[
  Zet hier tekst die los van je betoog staat.
]

#bibliography(read("references.bib", encoding: none))
