import XCTest

/// System test of Simple Office through its real screen; the iOS twin of
/// scripts/test-android-gui.shs. Elements are found by accessibility label.
final class OfficeUITests: XCTestCase {
    let app = XCUIApplication()

    override func setUp() {
        continueAfterFailure = false
        XCUIDevice.shared.orientation = .portrait
        app.launch()
        XCTAssertTrue(app.webViews.firstMatch.waitForExistence(timeout: 30))
        // A document left open by an earlier test.
        if button("Back to documents").waitForExistence(timeout: 2) { button("Back to documents").tap() }
    }

    func button(_ label: String) -> XCUIElement { app.webViews.buttons[label].firstMatch }

    func see(_ text: String, _ line: UInt = #line) {
        let hit = app.webViews.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS %@ OR value CONTAINS %@", text, text)).firstMatch
        XCTAssertTrue(hit.waitForExistence(timeout: 15), "expected to see: \(text)", line: line)
    }

    func gone(_ text: String, _ line: UInt = #line) {
        let hit = app.webViews.descendants(matching: .any)
            .matching(NSPredicate(format: "label CONTAINS %@ OR value CONTAINS %@", text, text)).firstMatch
        XCTAssertTrue(hit.waitForNonExistence(timeout: 15), "expected to be gone: \(text)", line: line)
    }

    func tap(_ label: String, _ line: UInt = #line) {
        XCTAssertTrue(button(label).waitForExistence(timeout: 15), "nothing to tap: \(label)", line: line)
        button(label).tap()
    }

    func shot(_ name: String) {
        let picture = XCTAttachment(screenshot: XCUIScreen.main.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    func set(_ cell: String, _ value: String) {
        let field = app.webViews.textFields["Cell \(cell)"]
        if !field.exists {
            app.webViews.descendants(matching: .any)
                .matching(NSPredicate(format: "label == %@ OR label BEGINSWITH %@", cell, cell + ", ")).firstMatch
                .coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        }
        XCTAssertTrue(field.waitForExistence(timeout: 15), "no field for \(cell)")
        field.tap()
        if let old = field.value as? String, !old.isEmpty {
            field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: old.count))
        }
        field.typeText(value)
        tap("OK")
    }

    func testSheetCalculatesUndoesAndExports() {
        see("Welcome")
        shot("1-library")
        tap("Sheet")
        set("A1", "5"); set("A2", "7"); set("A3", "=SUM(A1:A2)*2")
        see("A3, 24")
        // The keyboard covers no part of the app.
        let field = app.webViews.textFields["Cell A4"]
        field.tap()
        if app.keyboards.firstMatch.waitForExistence(timeout: 5) {
            shot("2-keyboard")
            let status = app.webViews.staticTexts["Saved"].firstMatch
            XCTAssertLessThanOrEqual(status.frame.maxY, app.keyboards.firstMatch.frame.minY + 1)
        }
        set("B1", "=A1/0")
        see("#DIV/0!")
        tap("Undo"); gone("#DIV/0!")
        shot("2-sheet")
        tap("Export"); tap("Excel (XLSX)")
        // The system save dialog runs in another process.
        let save = app.buttons.matching(NSPredicate(format: "label IN %@", ["Save", "저장", "Move", "이동"])).firstMatch
        XCTAssertTrue(save.waitForExistence(timeout: 20), "the save dialog did not open")
        save.tap()
        // Exports outlive the app: an earlier run may have left the same file.
        // The confirmation fades, so watch for it and the dialog together.
        let replace = app.alerts.buttons.matching(NSPredicate(format: "label IN %@", ["Replace", "대치"])).firstMatch
        let done = app.webViews.staticTexts["Exported"].firstMatch
        for _ in 0..<40 where !done.exists {
            if replace.exists { replace.tap() }
            usleep(250_000)
        }
        XCTAssertTrue(done.exists, "the export was not confirmed")
    }

    func testDocumentSurvivesTermination() {
        tap("Document")
        let editor = app.webViews.textViews["Document text"]
        XCTAssertTrue(editor.waitForExistence(timeout: 15))
        editor.tap()
        editor.typeText("Quarterly plan")
        tap("Heading")
        see("# Quarterly plan")
        editor.typeText("\n\nkept words")
        see("kept words")
        tap("Preview"); gone("# Quarterly plan"); see("Quarterly plan")
        shot("3-document")
        app.terminate()
        app.launch()
        see("kept words")
    }

    /// Syllables are composed key by key; a redraw in between would split them.
    func testKoreanComposition() throws {
        func hangul(_ keys: String) { for key in keys { app.keyboards.keys[String(key)].tap() } }
        tap("Document")
        let editor = app.webViews.textViews["Document text"]
        XCTAssertTrue(editor.waitForExistence(timeout: 15))
        editor.tap()
        XCTAssertTrue(app.keyboards.firstMatch.waitForExistence(timeout: 10))
        // A new device covers the keyboard with an introduction that takes the taps.
        let intro = app.buttons.matching(NSPredicate(format: "label IN {'Continue', '계속'}")).firstMatch
        if intro.waitForExistence(timeout: 3) { intro.tap(); XCTAssertTrue(intro.waitForNonExistence(timeout: 5)) }
        try XCTSkipUnless(app.keyboards.keys["ㅎ"].exists, "no Korean keyboard on this device")
        hangul("ㅎㅏㄴㄱㅡㄹ")
        sleep(2)  // longer than the save delay
        hangul("ㅁㅜㄴㅅㅓ")
        see("한글문서")
        tap("Back to documents")
        tap("Sheet")
        let field = app.webViews.textFields["Cell A1"]
        XCTAssertTrue(field.waitForExistence(timeout: 15))
        field.tap()
        hangul("ㅎㅏㅂㅅㅏㄴ")
        tap("OK")
        see("A1, 합산")
    }

    func testSlidesAndRotation() {
        tap("Slides"); see("1 / 1")
        tap("Add slide"); see("2 / 2")
        tap("Previous"); see("1 / 2")
        tap("Present"); see("Subtitle")
        tap("Next"); see("Point")
        shot("4-slides")
        XCUIDevice.shared.orientation = .landscapeLeft
        see("Point")
        shot("5-landscape")
        XCUIDevice.shared.orientation = .portrait
        tap("Back to documents")
        see("Search documents")
    }
}
