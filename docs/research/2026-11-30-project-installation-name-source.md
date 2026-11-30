# Project and installation name source for the WP-51 wizard

Question: is there a verifiable source from which the empty-name wizard can propose a
project or installation name? Starting point was `project-format.md` §3.5, which lists
`ProjectInformation@Comment` as new since schema 21 but was never checked against schema 23.

## Evidence

Measured on six private demo exports (schema 11 ×1, 21 ×1, 23 ×4; bytes stay private,
only attribute presence is reported here):

- `ProjectInformation@Name` is present and non-empty in all six. It is the project name
  itself, so it is never an empty-name candidate with a source.
- `ProjectInformation@Comment` is absent in the schema 11 export and in the schema 23 exports
  that omit it, and present but empty (length 0) in the schema 21 export and in one
  schema 23 export. In no sample does it hold text.
- `Installation@Name` is empty in every sample, and the installation element carries no
  `Description` or `Comment` attribute in any known schema table (`known.rs`: 11, 21, 23).
- Public documentation (KNX Association ETS6 help, "Projektübersicht"/"Metadaten"/"Details")
  describes the project name as a user-edited title with separate metadata fields. It names
  no rule that derives a name from the comment or from another field.

## Finding

- No verifiable source for installation names was found: none in any known schema table (11, 21, 23) and none in the samples. The samples are demo exports and may not be representative, so an empty `Installation@Name` there does not prove it is always empty.
- `ProjectInformation@Comment` is a free-text note whose meaning as a name or description of
  the project is not documented, and every observed value is empty. Proposing it as a name
  would be a guess, so the importer keeps retaining it unmodelled (no loss: it is exported
  verbatim from the retained attributes).

## Decision

Project and installation names stay manual in the wizard. No domain field, migration,
importer change or recipe is added (the WP-51 domain-field/migration/importer/recipe part is dropped). Revisit only if a public
source or a non-empty real-world `Comment` sample shows a stable naming convention.
