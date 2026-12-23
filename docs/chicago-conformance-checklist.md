# TypeWriter Chicago: conformance checklist

Every layout and citation rule that the TypeWriter Chicago pack follows, as a
question to answer with yes or no. The rules come from a faculty style guide
that is based on the author-date system of The Chicago Manual of Style, 17th
edition.

"Checked by" names the tests of the pack, as `file::test` in
`packs/typewriter-chicago/tests/tests/`. "Manual" is for what a program can't
check. A test makes sure that no row is empty and that every named test exists.
The look of both starter documents is compared with approved pages in
`packs/typewriter-chicago/tests/approved/`.

The guide's advice on writing style and argument is not part of this list.

## Title page

| ID | Question | Checked by |
|---|---|---|
| T-01 | Is the title on the first page, bold and larger than the body text? | `layout::the_title_is_alone_on_the_first_page`, `layout::the_title_is_bold`, `layout::the_title_is_larger_than_the_text` |
| T-02 | Is the subtitle, if there is one, smaller than the title and larger than the body text? | `layout::the_subtitle_is_smaller_than_the_title_but_larger_than_the_text`, `layout::an_empty_subtitle_leaves_no_space` |
| T-03 | Does the first page show the author's name? | `layout::the_title_page_shows_the_author` |
| T-04 | Does the first page show the student number? | `layout::the_title_page_shows_the_student_number`, `layout::a_missing_student_number_leaves_out_its_line`, `layout::an_empty_student_number_leaves_out_its_line` |
| T-05 | Does the first page show the word count? | `word_count::the_title_page_shows_the_number_of_words` |

## Page and text

| ID | Question | Checked by |
|---|---|---|
| L-01 | Is the body text 12 pt Times New Roman, or a free font with the same widths? | `layout::the_text_uses_the_bundled_font_at_12_pt` |
| L-02 | Is the line spacing 1.5? | `layout::lines_are_20_7_pt_apart_also_between_paragraphs` |
| L-03 | Are the pages A4 with margins of 2.54 cm? | `layout::pages_are_a4_with_margins_of_2_54_cm` |
| L-04 | Are the pages after the title page numbered? | `layout::pages_are_numbered_from_2_after_the_title_page` |
| L-05 | Is the text aligned left, with justified text as an option? | `layout::the_text_is_justified_only_on_request` |
| L-06 | Does every paragraph start on a new line without a blank line before it? | `layout::lines_are_20_7_pt_apart_also_between_paragraphs` |
| L-07 | Is the first line of a paragraph indented? | `layout::a_paragraph_after_another_is_indented` |
| L-08 | Does the first paragraph after a heading start at the margin? | `layout::the_first_paragraph_after_a_heading_is_not_indented` |
| L-09 | Does a paragraph at the top of a page start at the margin? | **No.** Deviation 1 |
| L-10 | Is the first paragraph after a block quotation or an illustration indented like any other? | `layout::a_paragraph_after_a_quotation_or_illustration_is_indented`, `layout::text_directly_after_a_quotation_continues_the_paragraph` |

## Headings and structure

| ID | Question | Checked by |
|---|---|---|
| H-01 | Do headings have the size of the body text, in bold? | `layout::a_heading_has_the_size_of_the_text`, `layout::headings_are_bold_and_headings_of_subsections_italic` |
| H-02 | Is there a blank line before a heading? | `layout::a_blank_line_precedes_a_heading_and_none_follows` |
| H-03 | Are the headings of subsections italic instead of bold? | `layout::headings_are_bold_and_headings_of_subsections_italic`, `layout::section_headings_of_a_thesis_are_bold_and_subsections_italic` |
| H-04 | Short essay: does a new section continue on the same page? | `layout::a_new_section_of_an_essay_continues_on_the_same_page` |
| H-05 | Short essay: are there no table of contents and no heading numbers? | `layout::an_essay_has_no_contents_and_no_heading_numbers` |
| H-06 | Thesis: is there a table of contents after the title page? | `layout::a_thesis_has_a_table_of_contents_after_the_title_page` |
| H-07 | Thesis: are chapters and sections numbered? | `layout::chapters_and_sections_of_a_thesis_are_numbered` |
| H-08 | Thesis: does each chapter start on a new page? | `layout::every_chapter_starts_on_a_new_page` |

## Quotations

| ID | Question | Checked by |
|---|---|---|
| Q-01 | Are quotations in the text between single quotation marks? | `quotes::a_quotation_has_single_marks_in_both_languages` |
| Q-02 | Are quotations within a quotation between double quotation marks? | `quotes::quotations_inside_a_quotation_alternate` |
| Q-03 | Are quotations in the normal upright font? | `quotes::quotations_are_upright` |
| Q-04 | Is a block quotation indented on both sides? | `quotes::a_block_quotation_is_indented_on_both_sides` |
| Q-05 | Does a block quotation have no quotation marks around it? | `quotes::a_block_quotation_has_no_marks_but_keeps_those_inside` |
| Q-06 | Is there a blank line before and after a block quotation? | `quotes::a_blank_line_surrounds_a_block_quotation` |
| Q-07 | Is a quotation of about 40 words or more set as a block? | Manual: the writer chooses the block |
| Q-08 | Do dots show where words were left out: three within a sentence, four if the end of a sentence is left out too? | Manual: the writer types them |
| Q-09 | Are words that the writer added to a quotation between square brackets? | Manual: the writer types them |
| Q-10 | Does the writer say so when the italics or the translation in a quotation are their own? | Manual: the writer types it with the citation |
| Q-11 | Are foreign words without a translation in italics, but whole quotations in a foreign language not? | Manual: the writer marks them |
| Q-12 | Is the source of a quotation shown when the quotation names it? | `quotes::a_block_quotation_shows_its_source`, `quotes::a_quotation_in_the_text_shows_its_source_after_the_marks` |

## Citations in the text

| ID | Question | Checked by |
|---|---|---|
| C-01 | Does a citation give surname, year and, after a comma, the pages, all in parentheses? | `source_types::book_in_the_text` |
| C-02 | Are several works in one citation separated by a semicolon and a space? | `source_types::book_in_the_text`, `names::authors_with_the_same_surname_get_initials` |
| C-03 | Can the author be named in the sentence, with year and pages in parentheses? | `ibid::a_repeated_citation_with_the_name_in_the_sentence_becomes_ibid`, `names::a_name_that_stands_in_for_an_author_can_be_in_the_sentence`, `names::a_citation_next_to_any_name_in_the_sentence_keeps_its_parentheses`, `names::a_citation_next_to_only_a_name_keeps_its_parentheses`, `names::an_author_in_the_sentence_without_a_year_has_no_empty_parentheses`, `names::a_set_rule_can_put_every_name_in_the_sentence`, `names::a_name_in_the_sentence_ignores_the_form_in_a_set_rule`, `names::a_work_that_is_cited_only_inside_context_can_be_in_the_sentence`, `names::a_name_in_the_sentence_takes_its_pages_from_a_set_rule`, `random_ibid::random_series_of_citations_follow_the_rules` |
| C-04 | Are two or three authors all named, with "and" or "en" before the last? | `names::two_authors`, `names::two_authors_in_dutch`, `names::four_authors_are_shortened_in_the_text_only` |
| C-05 | Are four or more authors shortened to the first author and "et al."? | `names::four_authors_are_shortened_in_the_text_only`, `names::et_al_is_the_same_in_dutch` |
| C-06 | Is a repeated citation of the same work shortened to "ibid.", with the pages if given? | `ibid::a_repeated_citation_becomes_ibid`, `ibid::next_to_another_citation_the_full_form_is_used`, `ibid::citations_in_a_footnote_follow_the_text`, `ibid::an_invisible_citation_breaks_the_chain`, `ibid::a_repeated_citation_with_the_name_in_the_sentence_becomes_ibid`, `ibid::ibid_works_in_a_list_with_typed_numbers`, `random_ibid::random_series_of_citations_follow_the_rules`; next to each other: deviations 6 and 7 |
| C-07 | Do authors with the same surname get their initials? | `names::authors_with_the_same_surname_get_initials`, `names::a_yaml_file_gets_initials_too`, `names::initials_have_a_space_between_them`, `names::initials_of_a_hyphenated_name_keep_the_hyphen_without_a_space` |
| C-08 | Do works by the same author from the same year get a, b, c after the year? | `years::letters_follow_the_order_of_the_titles`, `years::a_yaml_file_gets_letters_too`, `years::many_groups_of_works_get_letters`, `entries::a_bib_file_is_read_as_it_is_printed`, `entries::a_yaml_file_is_read_as_it_is_printed` |
| C-09 | Is a newspaper or magazine article, website, blog or report without an author cited by the name of its newspaper, magazine or organisation, in italics? | `source_types::a_newspaper_is_in_italics_in_the_text_and_in_the_bibliography`, `source_types::a_website_without_an_author_goes_by_its_organisation`, `names::a_name_that_stands_in_for_an_author_can_be_in_the_sentence` |
| C-10 | Is a Dutch surname prefix part of the name in a citation? | `names::a_surname_prefix_is_part_of_the_name` |
| C-11 | Is a personal communication or lecture cited with the person, the occasion and the date, and left out of the bibliography? | Manual: the writer types it as text |
| C-12 | Does a source within a source name both, with only the source that was read in the bibliography? | Manual: the writer types it as text. `ibid::an_invisible_citation_breaks_the_chain` covers the entry in the bibliography |
| C-13 | Does the full stop of a sentence come after the closing parenthesis of its citation? | Manual: the writer types the citation before the full stop |
| C-14 | Can the name stand earlier in the sentence, with only year and pages in parentheses? | `ibid::a_year_keeps_its_pages_and_becomes_ibid_when_repeated`, `ibid::a_year_with_a_letter_and_pages_has_one_letter`, `names::a_year_takes_its_pages_from_a_set_rule`, `random_ibid::random_series_of_citations_follow_the_rules` |
| C-15 | Is any other work without an author, editor or translator cited by its title: in italics for a book, in quotation marks for the rest? | `source_types::only_newspapers_websites_and_reports_go_by_another_name_than_their_title`, `bibliography_order::a_work_without_people_has_the_place_of_the_name_that_is_printed`, `names::a_name_that_stands_in_for_an_author_can_be_in_the_sentence` |

## Bibliography

| ID | Question | Checked by |
|---|---|---|
| B-01 | Does the bibliography list every cited work, and only cited works? | `source_types::the_bibliography_lists_only_cited_works` |
| B-02 | Is it in alphabetical order of the first author's surname, or of the name or title that takes its place? | `bibliography_order::the_bibliography_ignores_a_surname_prefix_when_sorting`, `bibliography_order::a_work_without_people_has_the_place_of_the_name_that_is_printed`, `entries::a_bib_file_is_read_as_it_is_printed`, `entries::a_yaml_file_is_read_as_it_is_printed` |
| B-03 | Do works by one author come before works by that author with others? | `bibliography_order::a_repeated_author_becomes_a_long_dash` |
| B-04 | Are works by the same author from the same year in alphabetical order of title? | `years::letters_follow_the_order_of_the_titles` |
| B-05 | Are all lines of an entry indented except the first? | `bibliography_order::entries_have_a_hanging_indent_and_the_line_distance_of_the_text` |
| B-06 | Is a repeated author, or group of authors, replaced by a 3-em dash? | `bibliography_order::a_repeated_author_becomes_a_long_dash`, `bibliography_order::a_repeated_group_or_translator_becomes_one_dash`, `bibliography_order::repeated_editors_and_translators_become_one_dash`, `names::a_name_with_a_straight_or_curly_apostrophe_is_the_same_name`, `names::an_apostrophe_in_a_first_name_can_be_straight_or_curly` |
| B-07 | Is only the first author's name inverted? | `names::two_authors` |
| B-08 | Are all authors listed, also when there are four or more? | `names::four_authors_are_shortened_in_the_text_only` |
| B-09 | Book: author, year, title in italics, place, publisher? | `source_types::book_in_the_bibliography`, `source_types::a_comma_before_t_keeps_its_space_in_every_field` |
| B-10 | Book with only an editor or translator: that person first, with the role? | `source_types::a_translator_can_take_the_place_of_the_author`, `source_types::an_edited_collection_is_a_book` |
| B-11 | Book with an author and an editor or translator: the second person after the title? | `source_types::a_translator_next_to_an_author_follows_the_title`, `names::an_editor_with_t_in_the_name_has_a_curly_apostrophe`, `names::a_separate_prefix_with_t_of_an_editor_has_a_curly_apostrophe`, `names::a_separate_prefix_with_t_in_the_book_of_a_chapter_has_a_curly_apostrophe` |
| B-12 | Later edition: the edition after the title? | `source_types::a_later_edition_follows_the_title` |
| B-13 | Chapter: title in quotation marks, then the book in italics, its editors and the pages? | `source_types::a_chapter_names_its_book`, `names::only_the_title_of_the_book_of_a_chapter_is_in_italics` |
| B-14 | Journal article: title in quotation marks, journal in italics, volume, issue if given, and pages, without publisher and place? | `source_types::an_article_in_a_printed_journal`, `source_types::the_issue_of_a_journal_follows_the_volume`, `source_types::articles_and_theses_leave_out_the_publisher_and_place`, `source_types::articles_and_theses_in_a_yaml_file_leave_them_out_too` |
| B-15 | Online article: access date, and the DOI or else the URL? | `source_types::an_online_article_has_an_access_date_and_a_doi`, `source_types::an_online_article_without_a_doi_has_a_url` |
| B-16 | Newspaper or magazine article: title in quotation marks, newspaper in italics, and the day, without publisher and place? | `source_types::a_newspaper_article_has_a_day`, `source_types::dates_follow_the_language`, `source_types::a_newspaper_is_in_italics_in_the_text_and_in_the_bibliography`, `source_types::articles_and_theses_leave_out_the_publisher_and_place`, `source_types::articles_and_theses_in_a_yaml_file_leave_them_out_too` |
| B-17 | Review: the reviewed work and its author after the title of the review? | `source_types::a_review_names_the_reviewed_work`, `source_types::a_review_can_do_without_a_title` |
| B-18 | Thesis: title in quotation marks, the kind of thesis and the university, without a separate place? | `source_types::a_thesis_names_its_kind_and_university`, `source_types::articles_and_theses_leave_out_the_publisher_and_place`, `source_types::articles_and_theses_in_a_yaml_file_leave_them_out_too` |
| B-19 | Conference paper: the conference, the place and the dates? | `source_types::a_conference_paper_names_the_conference`; several days: deviation 2 |
| B-20 | Website: title in quotation marks, the date of access or of the last change, and the URL? | `source_types::a_website_has_an_access_date_and_a_url` |
| B-21 | Is a surname prefix ignored when sorting? | `bibliography_order::the_bibliography_ignores_a_surname_prefix_when_sorting`, `bibliography_order::a_surname_prefix_with_a_capital_or_apostrophe_is_ignored_when_sorting`, `bibliography_order::a_prefix_with_a_curly_apostrophe_is_ignored_when_sorting`, `bibliography_order::a_preposition_with_a_capital_before_t_is_part_of_the_prefix`, `bibliography_order::a_prefix_with_a_curly_mark_is_printed_after_the_first_name`, `bibliography_order::a_prefix_inside_the_braces_of_a_surname_is_ignored_when_sorting`, `bibliography_order::a_prefix_with_t_in_a_yaml_file_is_ignored_when_sorting`, `bibliography_order::a_name_with_van_t_has_one_place_with_a_dash_letters_and_initials`, `bibliography_order::a_prefix_with_a_tie_before_t_is_ignored_when_sorting`, `bibliography_order::a_work_in_a_yaml_file_can_have_the_key_author`, `bibliography_order::a_prefix_with_t_of_a_second_author_is_ignored_when_sorting`, `bibliography_order::an_organisation_with_van_t_in_a_yaml_file_keeps_its_name`, `bibliography_order::every_preposition_before_t_is_ignored_when_sorting`, `bibliography_order::a_prefix_from_the_list_can_have_a_curly_apostrophe` |
| B-22 | Online video: title in quotation marks, the kind of video, the date and the URL? | `source_types::a_video_describes_its_kind` |
| B-23 | Classic work: the year of the first edition with the entry? | `source_types::the_note_of_a_book_follows_the_publisher`; in the text: deviation 3 |
| B-24 | Is the article at the start of a title or the name of an organisation ignored when sorting? | `bibliography_order::an_article_does_not_count_when_sorting_newspapers_organisations_and_titles` |

## Illustrations

| ID | Question | Checked by |
|---|---|---|
| I-01 | Are tables, boxes and figures each numbered separately? | `illustrations::a_figure_has_its_title_below_it_and_every_kind_its_own_numbers` |
| I-02 | Are the number and title of a table or box above it? | `illustrations::a_table_has_its_title_above_it`, `illustrations::a_box_is_an_illustration_of_its_own_kind` |
| I-03 | Are the number and title of a figure below it? | `illustrations::a_figure_has_its_title_below_it_and_every_kind_its_own_numbers` |
| I-04 | Is there a source line under the illustration, and under the title of a figure? | `illustrations::a_source_line_is_below_the_illustration_or_the_title_of_a_figure`, `illustrations::a_source_line_directly_follows_the_table` |
| I-05 | Does the source line start with "Bron:" or "Source:" for the writer's own work based on others? | `illustrations::a_source_line_is_below_the_illustration_or_the_title_of_a_figure` |
| I-06 | Does it start with "Uit:" or "In:" for an illustration that was copied? | `illustrations::a_source_line_is_below_the_illustration_or_the_title_of_a_figure`, `illustrations::a_citation_in_a_source_line_is_complete_and_has_no_parentheses` |
| I-07 | Does the text mention every illustration? | Manual: the writer refers to its label |
| I-08 | Does the source line of a copied illustration give its number and page in the original? | Manual: the writer adds them to the citation, as in `@key[Table 4.2, 103]` |

## Word count

| ID | Question | Checked by |
|---|---|---|
| W-01 | Do headings and footnotes count? | `word_count::headings_and_footnotes_count_but_illustrations_and_citations_do_not` |
| W-02 | Are captions, source lines, the sources of quotations, tables, citations, the bibliography, the table of contents and the front page left out? | `word_count::headings_and_footnotes_count_but_illustrations_and_citations_do_not`, `word_count::a_table_of_contents_with_a_title_of_the_writer_does_not_count`, `word_count::the_word_for_a_heading_in_references_does_not_count`, `word_count::the_source_of_a_quotation_does_not_count` |
| W-03 | Does a word count from the editor replace the pack's own count? | `word_count::a_count_from_the_editor_replaces_that_of_the_template` |
| W-04 | Do the words in a box count, without its title and source line? | `word_count::the_words_in_a_box_count_but_not_its_title_and_source_line` |
| W-05 | Does a word with markup, a raised or lowered part or a box in it count once? | `word_count::a_raised_or_lowered_part_does_not_split_a_word`, `word_count::markup_inside_a_word_does_not_split_it`, `word_count::a_box_in_the_line_does_not_split_a_word` |
| W-06 | Do words of separate parts, such as a term and its description, count apart? | `word_count::a_term_is_not_part_of_the_first_word_of_its_description`, `word_count::the_parts_of_a_stack_are_not_one_word`, `word_count::boxes_with_a_width_are_not_part_of_one_word` |
| W-07 | Does a number count as a word? | `word_count::a_number_counts_as_a_word` |

## Known deviations

1. **L-09, indent at the top of a page.** A paragraph at the top of a page is
   indented like any other. Typst has no setting for this rule. A workaround that
   reads the position on the page did not settle in 7 of 240 test documents of
   about 38 pages, which gives a warning and a wrong indent. The best of five
   variants still failed in 2 of 240.
2. **B-19, a conference of several days.** From an `eventdate` with a range,
   Typst gives only the last day. Use `@unpublished` with the whole line in
   `note` instead: `note = {Paper presented at the annual meeting, Utrecht,
   November 21--24}`.
3. **B-23, a classic in the text.** "(Malinowski 1989 [1922], 310)" is not
   possible, because Typst does not pass on the original year. The bibliography
   does show it, with `note = {(1922)}`.
4. **C-03, C-06 and C-08, citations that the template can't read.** Inside `context`
   and `layout`, a citation is always complete, and so is the first one after it.
   A work that is cited only there gets no letter and comes at the end of the
   bibliography. With its name in the sentence (C-03), it is joined with a
   citation next to it, a missing year leaves "()", and only an author or editor
   is named.
5. **B-06, formulas in a name.** A repeated author with a formula in the name is
   printed again instead of replaced by a dash.
6. **C-06, "ibid." next to another citation.** Two citations next to each other
   have the full form, with these exceptions. "Ibid." still points to the right
   work.
   - If the second one is inside another element, such as italics, bold or
     coloured text, or if a footnote, a non-breaking space or a line break stands
     between them, both count as standing alone. So
     there can be "(ibid., 2) (ibid., 3)" or "(Okely 1983) (ibid., 5)", and also
     "(ibid.)" after "(Okely 1983; Moss 2011, 5)", which then means Moss.
   - A citation at the end of a footnote and one directly after that footnote
     count as neighbours, so both are complete.
   - A citation at the end of a block quotation is joined with the source of the
     quotation: "(Okely 1983; Moss 2011)". That doesn't show which one is the
     source. With a full stop or a word after the first one they stay apart.
7. **C-06, a citation directly after only a name.** With `form: "author"`, a
   citation of the same work right after the name is always complete: "Okely
   (Okely 1983, 5)", also where "(ibid., 5)" was possible.

## Choices where the guide is silent or contradicts itself

1. Co-authors have full first names in the bibliography, as in the guide's
   examples and the 17th edition. One remark in the guide asks for initials.
2. "Ibid." is used only if this citation and the one before both stand alone.
   With the name in the sentence it is "Okely (ibid., 3)". A year without pages
   stays a year, because it can be part of the sentence, but "ibid." can point to
   it. After an invisible citation or only the name of another work, the next
   citation is complete; only the name of the same work changes nothing. A
   citation next to an invisible one or to only a name is complete, and "ibid."
   can't point to it. Citations in tables, figures, source lines, term lists
   (`/ Term: …`), lists typed as `#list[…]` or `#enum[…]`, and most other
   elements, such as `#underline`, `#align` and `#link`, stay complete.
3. Two people with the same surname and the same initials are not told apart.
4. A surname prefix has a capital in a citation without initials: "(De Koning
   2013)", but "(A. de Koning 2013)".
5. Only the first paragraph of a section starts at the margin, so one after a
   block quotation, illustration, list or formula is indented. Text that follows
   the block without a blank line in the source continues the paragraph and stays
   at the margin.
6. The hanging indent of the bibliography is 18 pt, which Typst decides.
7. Page ranges are shortened as in the 17th edition: 405–50, and 403–5 where one
   example in the guide has 403–405.
8. Words in boxes count, because no rule in the guide leaves them out. Those in
   tables don't.
9. A work without a year gets no "n.d.". Two such works by the same author have
   the same citation.
10. A book without an author, editor or translator is cited by its title, as in
    the 17th edition. The guide has another name only for articles in newspapers
    and magazines, websites and blogs. A report goes by its institution.
11. If both an organisation and a person can be named, `author` decides: the name
    in `author = {{World Bank}}` is upright, and one that takes the place of a
    missing author is in italics, as the guide asks for newspapers and websites.
12. When sorting, "the", "a", "an", "de", "het", "een", "'t" and "'n" at the start
    of a title or the name of an organisation don't count, in both languages.
13. An article in a journal without volumes gets "no. 2" or "nr. 2", as in the
    17th edition.
