import XCTest

/// Taps through the app against a real partner, on an iPhone or iPad. Run with ../test-phone.sh.
final class PhoneTests: XCTestCase {
    private var app: XCUIApplication!
    private var isPad: Bool { UIDevice.current.userInterfaceIdiom == .pad }

    override func setUp() {
        continueAfterFailure = false
        app = XCUIApplication()
        app.launchEnvironment["HOPDROP_NAME"] = "Test iPhone"
        // A test that stopped early may have left it on its side.
        XCUIDevice.shared.orientation = .portrait
        app.launch()
    }

    /// The areas are buttons, or rows of the sidebar where there is one.
    private func open(_ area: String) {
        let either = app.descendants(matching: .any).matching(NSPredicate(
            format: "label == %@ AND (elementType == %d OR elementType == %d)", area,
            XCUIElement.ElementType.button.rawValue, XCUIElement.ElementType.cell.rawValue)).firstMatch
        XCTAssert(either.waitForExistence(timeout: 40), "no area called \(area)")
        either.tap()
        XCTAssert(app.navigationBars[area].waitForExistence(timeout: 10), "\(area) did not open")
    }

    private func tap(_ label: String, wait: TimeInterval = 40) {
        // Some buttons have an explanation after their title.
        let button = app.buttons.matching(NSPredicate(format: "label == %@ OR label BEGINSWITH %@", label, label + ", ")).firstMatch
        XCTAssert(button.waitForExistence(timeout: wait), "no button called \(label)")
        button.tap()
    }

    private func see(_ text: String, wait: TimeInterval = 40) {
        let found = app.descendants(matching: .any)[text].firstMatch
        XCTAssert(found.waitForExistence(timeout: wait), "never saw \(text)")
    }

    /// Long forms make their rows only once they come near the screen.
    private func scrollTo(_ element: XCUIElement) {
        for _ in 0..<12 where !(element.exists && element.isHittable) { app.swipeUp(velocity: .slow) }
        XCTAssert(element.exists, "never found \(element)")
    }

    private func keepPicture(_ name: String) {
        let picture = XCTAttachment(screenshot: app.screenshot())
        picture.name = name
        picture.lifetime = .keepAlways
        add(picture)
    }

    /// The partner offers a file, a note and a picture. Skip the note, and
    /// rename the file.
    func testReceivesAfterAccepting() {
        XCTAssert(app.buttons["Accept"].firstMatch.waitForExistence(timeout: 60), "nobody sent anything")
        keepPicture("invite")
        tap("Choose or Rename Files…")
        tap("note.txt")
        tap("Rename fromcli.bin")
        let field = app.alerts.textFields.firstMatch
        XCTAssert(field.waitForExistence(timeout: 10))
        field.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.5)).tap()
        field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: 20) + "renamed.bin")
        XCTAssertEqual(field.value as? String, "renamed.bin")
        tap("Rename")
        sleep(1)
        keepPicture("choose")
        tap("Accept 2 Files")
        let allow = XCUIApplication(bundleIdentifier: "com.apple.springboard").alerts.buttons["Allow"]
        if allow.waitForExistence(timeout: 20) {
            // A tap while the question still moves is lost.
            sleep(1)
            allow.tap()
        }
        see("Saved in Files, under On My \(isPad ? "iPad" : "iPhone") > Hopdrop and in Photos.")
        keepPicture("received")
        // The list below has it too.
        scrollTo(app.buttons.matching(NSPredicate(format: "label CONTAINS 'Test Partner'")).firstMatch)
    }

    /// Every area on its side, where an iPad has room for a sidebar, and its keys.
    func testFillsAnIPad() throws {
        try XCTSkipUnless(isPad)
        XCUIDevice.shared.orientation = .landscapeLeft
        defer { XCUIDevice.shared.orientation = .portrait }
        XCTAssert(app.buttons["Test Partner"].firstMatch.waitForExistence(timeout: 40))
        for area in ["Receive", "Settings", "Scan", "Send"] {
            open(area)
            sleep(1)
            keepPicture("wide-" + area)
        }
        // The simulator connects its keyboard with the first press, and loses that.
        app.typeKey("y", modifierFlags: .command)
        sleep(1)
        app.typeKey("t", modifierFlags: .command)
        XCTAssert(app.textViews["Text to send"].waitForExistence(timeout: 10), "the keyboard shortcut did nothing")
        keepPicture("wide-text")
        app.buttons["Cancel"].firstMatch.tap()
        sleep(1)
        app.typeKey("y", modifierFlags: .command)
        XCTAssert(app.navigationBars["Receive"].waitForExistence(timeout: 10), "⌘Y did nothing")
    }

    func testShowsEveryArea() {
        XCTAssert(app.buttons["Test Partner"].firstMatch.waitForExistence(timeout: 40))
        for area in ["Receive", "Settings", "Scan", "Send"] {
            open(area)
            sleep(1)
            if area == "Receive" { XCTAssert(app.buttons["Test iPhone"].firstMatch.exists, "this device's name is missing") }
            keepPicture("area-" + area)
        }
    }

    func testRemembersToAcceptByItself() {
        tap("Settings")
        tap("Receiving")
        let toggle = app.switches.matching(NSPredicate(format: "label BEGINSWITH 'Accept from known devices'")).firstMatch
        XCTAssert(toggle.waitForExistence(timeout: 10))
        keepPicture("receiving")
        scrollTo(app.buttons["Save to, Hopdrop"])
        tap("Save to, Hopdrop")
        // The picker belongs to the system, so only see that it opens.
        let cancel = app.buttons["Cancel"].firstMatch
        XCTAssert(cancel.waitForExistence(timeout: 20), "the folder picker did not open")
        keepPicture("picker")
        cancel.tap()
        app.swipeDown()
        app.swipeDown()
        sleep(1)
        for wanted in ["1", "0"] {
            toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0.5)).tap()
            let changed = NSPredicate(format: "value == %@", wanted)
            wait(for: [expectation(for: changed, evaluatedWith: toggle)], timeout: 20)
        }
    }

    func testSendsTextToANearbyDevice() {
        XCTAssert(app.buttons["Test Partner"].waitForExistence(timeout: 40))
        keepPicture("home")
        tap("Text")
        let editor = app.textViews["Text to send"]
        XCTAssert(editor.waitForExistence(timeout: 10))
        editor.tap()
        editor.typeText("hello from the phone")
        tap("Next")
        XCTAssert(app.staticTexts["Someone else"].waitForExistence(timeout: 10))
        sleep(1)
        keepPicture("targets")
        tap("Test Partner")
        see("Sent")
    }

    /// Picking the device first skips the step of choosing one.
    func testSendsFromADevice() {
        tap("Test Partner")
        tap("Send Text…")
        let editor = app.textViews["Text to send"]
        XCTAssert(editor.waitForExistence(timeout: 10))
        editor.tap()
        editor.typeText("straight to you")
        tap("Next")
        see("Sent")
        keepPicture("sent")
    }

    func testShowsTheReceiveSheet() {
        tap("Receive")
        tap("Receive with a Code…")
        XCTAssert(app.textFields["Code"].waitForExistence(timeout: 10))
        sleep(1)
        keepPicture("receive")
    }

    func testSharesACodeAndStops() {
        tap("Text")
        let editor = app.textViews["Text to send"]
        XCTAssert(editor.waitForExistence(timeout: 10))
        editor.tap()
        editor.typeText("x")
        tap("Next")
        tap("Show a Code")
        see("QR code")
        keepPicture("code")
        tap("Stop")
        see("Files")
    }

    func testRemembersTheNetworkSetting() {
        tap("Settings")
        tap("Advanced")
        let toggle = app.switches["Local network only"].firstMatch
        XCTAssert(toggle.waitForExistence(timeout: 10))
        scrollTo(toggle)
        sleep(1)
        let before = toggle.value as? String
        // The label is part of the switch, so tap its right-hand end.
        let end = toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0.5))
        end.tap()
        let changed = NSPredicate(format: "value != %@", before ?? "")
        wait(for: [expectation(for: changed, evaluatedWith: toggle)], timeout: 20)
        keepPicture("settings")
        end.tap()
        let restored = NSPredicate(format: "value == %@", before ?? "")
        wait(for: [expectation(for: restored, evaluatedWith: toggle)], timeout: 20)
    }

    private func write(_ text: String) {
        tap("Text")
        let editor = app.textViews["Text to send"]
        XCTAssert(editor.waitForExistence(timeout: 10))
        editor.tap()
        editor.typeText(text)
        tap("Next")
    }

    func testSendsToSeveralDevices() {
        XCTAssert(app.buttons["Second Partner"].waitForExistence(timeout: 40))
        write("to both of you")
        tap("Select")
        tap("Test Partner")
        tap("Second Partner")
        sleep(1)
        keepPicture("several")
        tap("Send to 2 Devices")
        see("Sent")
    }

    func testEditsTheSelection() {
        UIPasteboard.general.string = "from the clipboard"
        tap("Paste")
        let allow = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["Allow Paste"]
        if allow.waitForExistence(timeout: 5) { allow.tap() }
        see("from the clipboard")
        keepPicture("selection")
        tap("Remove from the clipboard")
        see("Files")
    }

    func testSharesALinkWithAPin() {
        write("behind a PIN")
        tap("Share a Web Link…")
        // The app remembers the choice, and another test turns it off.
        let needed = app.switches["Require a PIN"].firstMatch
        XCTAssert(needed.waitForExistence(timeout: 10))
        if needed.value as? String == "0" { needed.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0.5)).tap() }
        sleep(1)
        keepPicture("linkoptions")
        tap("Share")
        let pin = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH 'PIN'")).firstMatch
        XCTAssert(pin.waitForExistence(timeout: 40))
        keepPicture("link")
        tap("Stop")
        see("Files")
    }

    func testKeepsAFavorite() {
        tap("Second Partner")
        tap("Add to Favorites")
        let device = app.buttons["Second Partner"].firstMatch
        wait(for: [expectation(for: NSPredicate(format: "value == 'Favorite'"), evaluatedWith: device)], timeout: 20)
        keepPicture("favorites")
        tap("Second Partner")
        tap("Remove from Favorites")
        let gone = expectation(for: NSPredicate(format: "value != 'Favorite'"), evaluatedWith: device)
        wait(for: [gone], timeout: 10)
    }

    func testExplainsAWrongAddress() {
        tap("Enter an Address…")
        let field = app.alerts.textFields.firstMatch
        XCTAssert(field.waitForExistence(timeout: 10))
        field.tap()
        field.typeText("127.0.0.1:9")
        keepPicture("address")
        tap("Find")
        see("Something went wrong")
        tap("OK")
    }

    func testTakesAPhotoFromTheShareSheet() {
        let photos = XCUIApplication(bundleIdentifier: "com.apple.mobileslideshow")
        photos.launch()
        for label in ["Continue", "Not Now"] where photos.buttons[label].waitForExistence(timeout: 3) {
            photos.buttons[label].tap()
        }
        // Photos may reopen on the picture from the last run.
        if !photos.buttons["Share"].firstMatch.exists {
            // The first ones may be under the title.
            let photo = photos.images.matching(NSPredicate(format: "label CONTAINS 'Photo'")).element(boundBy: 5)
            XCTAssert(photo.waitForExistence(timeout: 20))
            photo.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        }
        XCTAssert(photos.buttons["Share"].firstMatch.waitForExistence(timeout: 10))
        photos.buttons["Share"].firstMatch.tap()
        let us = photos.descendants(matching: .any)["Hopdrop"].firstMatch
        XCTAssert(us.waitForExistence(timeout: 20), photos.debugDescription)
        us.tap()
        XCTAssert(app.staticTexts["Someone else"].waitForExistence(timeout: 20))
        keepPicture("shared")
        app.navigationBars.buttons["Cancel"].tap()
        see("Files")
    }

    /// Change the name and look around the other new settings.
    func testChangesTheName() {
        tap("Settings")
        app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Test iPhone'")).firstMatch.tap()
        for (wanted, first) in [("Kitchen phone", true), ("", false)] {
            let row = app.buttons.matching(NSPredicate(format: "label BEGINSWITH 'Name, '")).firstMatch
            scrollTo(row)
            row.tap()
            let field = app.alerts.textFields.firstMatch
            XCTAssert(field.waitForExistence(timeout: 10))
            field.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.5)).tap()
            field.typeText(String(repeating: XCUIKeyboardKey.delete.rawValue, count: 30) + wanted)
            tap("Save")
            XCTAssert(app.buttons["Name, \(first ? wanted : "Test iPhone")"].waitForExistence(timeout: 20))
            if first { keepPicture("device") }
        }
        app.navigationBars.buttons.firstMatch.tap()
        tap("Advanced")
        XCTAssert(app.buttons["Port, Automatic"].waitForExistence(timeout: 10))
        sleep(1)
        keepPicture("advanced")
        tap("Port, Automatic")
        app.alerts.textFields.firstMatch.typeText("80")
        // The alert moves up for the keyboard, and a tap meanwhile misses the button.
        sleep(1)
        tap("Save")
        see("Something went wrong")
        tap("OK")
        app.navigationBars.buttons.firstMatch.tap()
        scrollTo(app.buttons["Troubleshooting"])
        tap("Troubleshooting")
        see("A device doesn’t show up")
        keepPicture("help")
    }

    func testChangesColorAndLanguage() {
        tap("Settings")
        tap("Appearance")
        scrollTo(app.buttons["Green"])
        tap("Green")
        let language = { (label: String) in
            self.app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", label)).firstMatch
        }
        for (label, wanted, title) in [("Language", "العربية", "المظهر"), ("اللغة", "Deutsch", "Erscheinungsbild"), ("Sprache", "English", "Appearance")] {
            scrollTo(language(label))
            language(label).tap()
            let choice = app.buttons[wanted].firstMatch
            _ = app.buttons["English"].firstMatch.waitForExistence(timeout: 10)
            if wanted == "العربية" { keepPicture("languages") }
            scrollTo(choice)
            choice.tap()
            XCTAssert(app.navigationBars[title].waitForExistence(timeout: 10), title)
            sleep(1)
            keepPicture("settings-" + wanted)
            guard !isPad else { continue }
            app.tabBars.buttons.element(boundBy: 0).tap()
            sleep(1)
            keepPicture("home-" + wanted)
            app.tabBars.buttons.element(boundBy: 2).tap()
        }
        scrollTo(app.buttons["Blue"])
        tap("Blue")
    }

    /// The partner sends through the page, once the link is on the clipboard of the test.
    func testReceivesThroughALink() throws {
        tap("Receive")
        tap("Receive Through a Link…")
        let pin = app.switches["Require a PIN"].firstMatch
        XCTAssert(pin.waitForExistence(timeout: 10))
        if pin.value as? String == "1" { pin.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0.5)).tap() }
        sleep(1)
        keepPicture("inboxoptions")
        tap("Open Link")
        let link = app.staticTexts.matching(NSPredicate(format: "label BEGINSWITH 'http://'")).firstMatch
        XCTAssert(link.waitForExistence(timeout: 20))
        let page = try XCTUnwrap(URL(string: link.label))
        var request = URLRequest(url: page.appending(path: "text"))
        request.httpMethod = "POST"
        request.httpBody = Data("typed in a browser".utf8)
        let sent = expectation(description: "sent")
        URLSession.shared.dataTask(with: request) { _, answer, _ in
            if (answer as? HTTPURLResponse)?.statusCode == 200 { sent.fulfill() }
        }.resume()
        wait(for: [sent], timeout: 20)
        let row = app.descendants(matching: .any).matching(NSPredicate(format: "label CONTAINS 'typed in a browser'")).firstMatch
        XCTAssert(row.waitForExistence(timeout: 10))
        keepPicture("inbox")
        tap("Stop")
        see("Receive Through a Link…")
    }

    /// Sending to a device that wants a PIN.
    func testAsksForAPin() {
        write("needs a PIN")
        tap("Guarded Partner")
        let field = app.alerts.textFields.firstMatch
        XCTAssert(field.waitForExistence(timeout: 30))
        field.typeText("1111")
        // The area has the same name.
        app.alerts.buttons["Send"].tap()
        XCTAssert(app.alerts["Wrong PIN"].waitForExistence(timeout: 20))
        keepPicture("pin")
        app.alerts.textFields.firstMatch.typeText("2468")
        app.alerts.buttons["Send"].tap()
        see("Sent")
    }

    func testReceivesNothingWhileOff() {
        tap("Receive")
        // Its explanation follows, but only while it is on.
        let toggle = app.switches.matching(NSPredicate(format: "label BEGINSWITH 'Receiving'")).firstMatch
        XCTAssert(toggle.waitForExistence(timeout: 10))
        for wanted in ["0", "1"] {
            toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.93, dy: 0.5)).tap()
            wait(for: [expectation(for: NSPredicate(format: "value == %@", wanted), evaluatedWith: toggle)], timeout: 20)
            if wanted == "0" { keepPicture("off") }
        }
    }
}
