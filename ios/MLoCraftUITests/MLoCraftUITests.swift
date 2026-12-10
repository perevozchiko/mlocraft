import XCTest

final class MLoCraftUITests: XCTestCase {
    private func freshApp() -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-ui-testing", "-ui-testing-reset"]
        app.launch()
        return app
    }

    private func openSidebarSettingsMenu(_ app: XCUIApplication) {
        let openMenu = app.buttons["openMenu"]
        XCTAssertTrue(openMenu.waitForExistence(timeout: 5))
        openMenu.tap()
        let settingsMenu = app.buttons["settingsMenuButton"]
        XCTAssertTrue(settingsMenu.waitForExistence(timeout: 5))
        settingsMenu.tap()
    }

    private func swipe(_ app: XCUIApplication, from start: CGVector, to end: CGVector) {
        app.coordinate(withNormalizedOffset: start).press(
            forDuration: 0.05,
            thenDragTo: app.coordinate(withNormalizedOffset: end),
            withVelocity: .default,
            thenHoldForDuration: 0
        )
    }

    private func revealInEditor(_ element: XCUIElement, app: XCUIApplication) {
        for _ in 0..<12 {
            if element.exists && element.isHittable { return }
            app.swipeUp()
        }
        XCTAssertTrue(element.exists && element.isHittable)
    }

    private func editTask(_ name: String, app: XCUIApplication) {
        let edit = app.buttons["editSelectedTask"]
        if !edit.exists {
            app.buttons[name].coordinate(withNormalizedOffset: CGVector(dx: 0.25, dy: 0.5)).tap()
        }
        XCTAssertTrue(edit.waitForExistence(timeout: 5))
        edit.tap()
    }

    func testProjectConversionCancellationOrderingAndPersistence() {
        let app = freshApp()
        let name = "Explicit project task"
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText(name)
        app.buttons["saveInlineTask"].tap()
        editTask(name, app: app)
        let projectSettings = app.buttons["projectSettingsButton"]
        revealInEditor(projectSettings, app: app)
        projectSettings.tap()
        let isProject = app.switches["isProjectToggle"]
        XCTAssertTrue(isProject.waitForExistence(timeout: 5))
        XCTAssertEqual(isProject.value as? String, "0")
        isProject.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        app.navigationBars["Project"].buttons["Cancel"].tap()
        projectSettings.tap()
        XCTAssertEqual(isProject.value as? String, "0")
        isProject.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        app.buttons["saveProjectSettings"].tap()
        let order = app.switches["subtasksInOrderToggle"]
        XCTAssertTrue(order.isEnabled)
        order.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        app.buttons["saveTaskDetails"].tap()

        for expectedOrder in ["1", "0"] {
            app.terminate()
            app.launchArguments = ["-ui-testing"]
            app.launch()
            app.buttons["openMenu"].tap()
            app.buttons["section-projects"].tap()
            let projectsShown = expectation(for: NSPredicate(format: "label == %@", "Projects"),
                                            evaluatedWith: app.staticTexts["currentSectionTitle"])
            wait(for: [projectsShown], timeout: 5)
            XCTAssertTrue(app.buttons[name].waitForExistence(timeout: 5))
            editTask(name, app: app)
            revealInEditor(projectSettings, app: app)
            projectSettings.tap()
            XCTAssertEqual(isProject.value as? String, "1")
            app.navigationBars["Project"].buttons["Cancel"].tap()
            XCTAssertEqual(order.value as? String, expectedOrder)
            if expectedOrder == "1" {
                order.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
            }
            // Saving this empty project again must preserve its explicit type.
            app.buttons["saveTaskDetails"].tap()
        }
        editTask(name, app: app)
        revealInEditor(projectSettings, app: app)
        projectSettings.tap()
        isProject.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        app.buttons["saveProjectSettings"].tap()
        app.buttons["saveTaskDetails"].tap()
        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        app.buttons["openMenu"].tap()
        app.buttons["section-projects"].tap()
        XCTAssertTrue(app.staticTexts["No projects"].waitForExistence(timeout: 5)
                      || app.staticTexts["No tasks in this view"].exists)
        app.buttons["openMenu"].tap()
        app.buttons["section-all"].tap()
        XCTAssertTrue(app.buttons[name].waitForExistence(timeout: 5))
    }

    func testActionAvailabilityMatchesHistory() {
        let app = freshApp()
        app.buttons["Expanded actions"].tap()
        let undo = app.buttons["grid-Undo"]
        let redo = app.buttons["grid-Redo"]
        XCTAssertTrue(undo.waitForExistence(timeout: 5))
        XCTAssertFalse(undo.isEnabled)
        XCTAssertFalse(redo.isEnabled)
        XCTAssertFalse(app.buttons["grid-Delete"].isEnabled)
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText("History availability task")
        app.buttons["saveInlineTask"].tap()
        XCTAssertTrue(undo.isEnabled)
        XCTAssertFalse(redo.isEnabled)
        undo.tap()
        XCTAssertFalse(undo.isEnabled)
        XCTAssertTrue(redo.isEnabled)
        redo.tap()
        XCTAssertTrue(app.buttons["History availability task"].waitForExistence(timeout: 5))
        XCTAssertTrue(undo.isEnabled)
        XCTAssertFalse(redo.isEnabled)
    }

    func testReminderCanBeClearedAndStaysClearedAfterRelaunch() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText("Clear reminder task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons["Clear reminder task"]
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        let reminderButton = app.buttons["actionStrip-reminder"]
        XCTAssertTrue(reminderButton.waitForExistence(timeout: 5))
        reminderButton.tap()
        let toggle = app.switches["reminderToggle"]
        XCTAssertTrue(toggle.waitForExistence(timeout: 5))
        toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        XCTAssertEqual(toggle.value as? String, "1")
        app.navigationBars["Reminder"].buttons["Save"].tap()
        XCTAssertTrue(reminderButton.waitForExistence(timeout: 5))
        reminderButton.tap()
        XCTAssertEqual(toggle.value as? String, "1")
        toggle.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        app.navigationBars["Reminder"].buttons["Save"].tap()
        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        reminderButton.tap()
        XCTAssertTrue(toggle.waitForExistence(timeout: 5))
        XCTAssertEqual(toggle.value as? String, "0")
        XCTAssertTrue(app.staticTexts["No reminder"].exists)
    }

    func testTodayWorkloadVisibleWithoutTasksAndSettingsUseArchiveCriteria() {
        let app = freshApp()
        app.buttons["openMenu"].tap()
        app.buttons["section-today"].tap()
        XCTAssertTrue(app.staticTexts["Workload"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["No tasks in this view"].exists)
        openSidebarSettingsMenu(app)
        app.buttons["Settings"].tap()
        let cleanup = app.buttons["Archive & Cleanup"]
        for _ in 0..<4 {
            if cleanup.isHittable { break }
            app.swipeUp()
        }
        XCTAssertTrue(cleanup.isHittable)
        cleanup.tap()
        app.buttons["Archive Completed Tasks"].tap()
        XCTAssertTrue(app.navigationBars["Archive Completed"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Matching Workspace Records"].exists)
        XCTAssertFalse(app.buttons["Archive 0 Records"].isEnabled)
    }

    func testHorizontalSwipesOpenAndCloseSidebarWithoutOpeningTaskProperties() {
        let app = freshApp()
        XCTAssertTrue(app.buttons["openMenu"].waitForExistence(timeout: 10))

        swipe(app, from: CGVector(dx: 0.8, dy: 0.6), to: CGVector(dx: 0.2, dy: 0.6))
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)

        swipe(app, from: CGVector(dx: 0.2, dy: 0.6), to: CGVector(dx: 0.8, dy: 0.6))
        XCTAssertTrue(app.buttons["section-inbox"].waitForExistence(timeout: 5))

        swipe(app, from: CGVector(dx: 0.9, dy: 0.6), to: CGVector(dx: 0.3, dy: 0.6))
        XCTAssertTrue(app.buttons["section-inbox"].waitForNonExistence(timeout: 5))
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)

        swipe(app, from: CGVector(dx: 0.2, dy: 0.6), to: CGVector(dx: 0.8, dy: 0.6))
        XCTAssertTrue(app.buttons["section-inbox"].waitForExistence(timeout: 5))
        app.buttons["section-inbox"].tap()
        XCTAssertTrue(app.staticTexts["Inbox"].waitForExistence(timeout: 5))
    }

    func testPartialSidebarDragsSettleAndBackdropClosesMenu() {
        let app = freshApp()
        let inbox = app.buttons["section-inbox"]
        func drag(from start: CGFloat, to end: CGFloat) {
            app.coordinate(withNormalizedOffset: CGVector(dx: start, dy: 0.6)).press(
                forDuration: 0.05,
                thenDragTo: app.coordinate(withNormalizedOffset: CGVector(dx: end, dy: 0.6)),
                withVelocity: .slow,
                thenHoldForDuration: 0.5
            )
        }

        // A partial reveal returns to closed after a slow release before halfway.
        drag(from: 0.2, to: 0.45)
        XCTAssertFalse(inbox.exists)
        drag(from: 0.2, to: 0.8)
        XCTAssertTrue(inbox.waitForExistence(timeout: 5))
        // A partial closing drag returns to open; selection remains unchanged.
        drag(from: 0.6, to: 0.4)
        XCTAssertTrue(inbox.isHittable)
        XCTAssertEqual(app.staticTexts["currentSectionTitle"].label, "All Tasks")
        app.coordinate(withNormalizedOffset: CGVector(dx: 0.95, dy: 0.5)).tap()
        XCTAssertTrue(inbox.waitForNonExistence(timeout: 5))

        app.buttons["openMenu"].tap()
        XCTAssertTrue(inbox.waitForExistence(timeout: 5))
        drag(from: 0.6, to: 0.05)
        XCTAssertTrue(inbox.waitForNonExistence(timeout: 5))
    }

    func testLeftSwipeOpensSelectedTaskPreviewAndKeepsSelectionAfterSidebarDismissal() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let input = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(input.waitForExistence(timeout: 5))
        input.typeText("Swipe properties task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons["Swipe properties task"]
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()

        // A swipe across the title must coexist with its tap and long-press recognizers.
        XCTAssertTrue(app.buttons["editSelectedTask"].exists)
        let listHeaderY = app.buttons["openMenu"].frame.midY
        let y = (task.frame.midY - app.frame.minY) / app.frame.height
        swipe(app, from: CGVector(dx: 0.25, dy: y), to: CGVector(dx: 0.8, dy: y))
        XCTAssertTrue(app.buttons["section-inbox"].waitForExistence(timeout: 5))
        swipe(app, from: CGVector(dx: 0.9, dy: 0.6), to: CGVector(dx: 0.3, dy: 0.6))
        XCTAssertTrue(app.buttons["section-inbox"].waitForNonExistence(timeout: 5))
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)

        XCTAssertTrue(app.buttons["editSelectedTask"].exists)

        swipe(app, from: CGVector(dx: 0.8, dy: y), to: CGVector(dx: 0.25, dy: y))
        XCTAssertTrue(app.navigationBars["Task Preview"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Swipe properties task"].exists)
        XCTAssertEqual(app.navigationBars["Task Preview"].frame.midY, listHeaderY, accuracy: 12)
        XCTAssertFalse(app.buttons["openMenu"].isHittable)
        swipe(app, from: CGVector(dx: 0.5, dy: 0.35), to: CGVector(dx: 0.5, dy: 0.75))
        XCTAssertTrue(app.navigationBars["Task Preview"].exists)
        swipe(app, from: CGVector(dx: 0.2, dy: 0.6), to: CGVector(dx: 0.8, dy: 0.6))
        XCTAssertTrue(app.navigationBars["Task Preview"].waitForNonExistence(timeout: 5))
        XCTAssertTrue(app.buttons["editSelectedTask"].exists, app.debugDescription)

        // MLO also opens the selected task when swiping over empty list space.
        swipe(app, from: CGVector(dx: 0.8, dy: 0.6), to: CGVector(dx: 0.2, dy: 0.6))
        XCTAssertTrue(app.navigationBars["Task Preview"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Swipe properties task"].exists)
        app.buttons["Move Task..."].tap()
        XCTAssertTrue(app.navigationBars["Move"].waitForExistence(timeout: 5))
        app.buttons["Cancel"].tap()
        XCTAssertTrue(app.navigationBars["Task Preview"].waitForExistence(timeout: 5))
        app.navigationBars.buttons["Edit"].tap()
        XCTAssertTrue(app.navigationBars["Edit Task"].waitForExistence(timeout: 5))
        app.buttons["Cancel"].tap()
        XCTAssertTrue(app.buttons["editSelectedTask"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)
    }

    func testShortAndVerticalDragsDoNotNavigateAndEditingModesKeepTheirGestures() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let input = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(input.waitForExistence(timeout: 5))
        input.typeText("Swipe guard task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons["Swipe guard task"]
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()

        for (start, end) in [
            (CGVector(dx: 0.45, dy: 0.6), CGVector(dx: 0.55, dy: 0.6)),
            (CGVector(dx: 0.55, dy: 0.6), CGVector(dx: 0.45, dy: 0.6)),
            (CGVector(dx: 0.5, dy: 0.7), CGVector(dx: 0.7, dy: 0.4)),
        ] {
            swipe(app, from: start, to: end)
            XCTAssertFalse(app.buttons["section-inbox"].exists)
            XCTAssertFalse(app.navigationBars["Task Preview"].exists)
        }

        app.buttons["Reorder tasks"].tap()
        swipe(app, from: CGVector(dx: 0.2, dy: 0.6), to: CGVector(dx: 0.8, dy: 0.6))
        XCTAssertFalse(app.buttons["section-inbox"].exists)
        app.buttons["Reorder tasks"].tap()

        app.buttons["Expanded actions"].tap()
        app.buttons["grid-Multiselect"].tap()
        swipe(app, from: CGVector(dx: 0.2, dy: 0.5), to: CGVector(dx: 0.8, dy: 0.5))
        swipe(app, from: CGVector(dx: 0.8, dy: 0.5), to: CGVector(dx: 0.2, dy: 0.5))
        XCTAssertFalse(app.buttons["section-inbox"].exists)
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)
        XCTAssertTrue(app.buttons["multiselectDone"].exists)
    }

    func testNavigationDragsStayDisabledDuringTextEntry() {
        let app = freshApp()
        func checkDragsStayInEditor() {
            swipe(app, from: CGVector(dx: 0.2, dy: 0.4), to: CGVector(dx: 0.8, dy: 0.4))
            swipe(app, from: CGVector(dx: 0.8, dy: 0.4), to: CGVector(dx: 0.2, dy: 0.4))
            XCTAssertFalse(app.buttons["section-inbox"].exists)
            XCTAssertFalse(app.navigationBars["Task Preview"].exists)
            XCTAssertTrue(app.keyboards.firstMatch.exists)
        }

        app.buttons["addTask"].tap()
        let newTitle = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(newTitle.waitForExistence(timeout: 5))
        newTitle.typeText("Text entry gesture task")
        checkDragsStayInEditor()
        XCTAssertTrue(newTitle.exists)
        app.buttons["saveInlineTask"].tap()

        app.buttons["Text entry gesture task"].coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).doubleTap()
        let title = app.textFields["inlineEditTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        checkDragsStayInEditor()
        XCTAssertTrue(title.exists)
        title.typeText("\n")

        let filter = app.textFields["taskFilter"]
        filter.tap()
        filter.typeText("Text entry")
        checkDragsStayInEditor()
        XCTAssertTrue(app.buttons["Text entry gesture task"].exists)
        app.buttons["searchDone"].tap()
    }

    func testNavigationSwipesPreserveVerticalTaskScrolling() {
        let app = freshApp()
        let input = app.textFields["inlineTaskTitle"]
        let names = (1...18).map { "Scroll task \($0)" }
        for name in names {
            app.buttons["addTask"].tap()
            XCTAssertTrue(input.waitForExistence(timeout: 5))
            input.typeText(name)
            app.buttons["saveInlineTask"].tap()
        }

        app.swipeDown()
        let first = app.buttons[names[0]]
        let last = app.buttons[names[names.count - 1]]
        XCTAssertTrue(first.waitForExistence(timeout: 5))
        XCTAssertTrue(first.isHittable)
        XCTAssertFalse(last.isHittable)
        for _ in 0..<3 {
            if last.isHittable { break }
            app.collectionViews.firstMatch.swipeUp()
        }
        XCTAssertTrue(last.waitForExistence(timeout: 5), app.debugDescription)
        XCTAssertTrue(last.isHittable, app.debugDescription)
        XCTAssertFalse(app.buttons["section-inbox"].exists)
        XCTAssertFalse(app.navigationBars["Task Preview"].exists)
    }

    func testNavigationAndInlineTaskPersistence() {
        let app = freshApp()
        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 10))
        app.buttons["openMenu"].tap()
        XCTAssertTrue(app.buttons["section-inbox"].waitForExistence(timeout: 5))
        app.buttons["section-inbox"].tap()
        XCTAssertTrue(app.staticTexts["Inbox"].exists)
        let sidebarClosed = expectation(for: NSPredicate(format: "exists == false"),
                                        evaluatedWith: app.buttons["section-inbox"])
        wait(for: [sidebarClosed], timeout: 5)

        app.buttons["addTask"].tap()
        let title = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        title.typeText("UI test task")
        app.buttons["saveInlineTask"].tap()
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "label CONTAINS %@", "UI test task")).firstMatch.waitForExistence(timeout: 5))

        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        app.buttons["openMenu"].tap()
        app.buttons["section-inbox"].tap()
        XCTAssertTrue(app.buttons.matching(NSPredicate(format: "label CONTAINS %@", "UI test task")).firstMatch.waitForExistence(timeout: 5))
    }

    func testSidebarSearchOpensAllTasksWithMatchingResult() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let taskTitle = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(taskTitle.waitForExistence(timeout: 5))
        taskTitle.typeText("Sidebar search target")
        app.buttons["saveInlineTask"].tap()

        app.buttons["openMenu"].tap()
        app.buttons["section-inbox"].tap()
        app.buttons["openMenu"].tap()
        let search = app.textFields["sidebarSearch"]
        XCTAssertTrue(search.waitForExistence(timeout: 5))
        search.tap()
        search.typeText("Sidebar search target\n")

        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["Sidebar search target"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["section-inbox"].exists)
    }

    func testReturnCreatesConsecutiveRootTasksAndEmptyReturnClosesEntry() {
        let app = freshApp()
        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 10))
        app.buttons["addTask"].tap()

        let title = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        title.typeText("First root task\n")
        XCTAssertTrue(app.buttons["First root task"].waitForExistence(timeout: 5))
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        XCTAssertEqual(title.value as? String, "New task")

        title.typeText("Second root task\n")
        XCTAssertTrue(app.buttons["Second root task"].waitForExistence(timeout: 5))
        XCTAssertTrue(title.waitForExistence(timeout: 5))

        title.typeText("\n")
        XCTAssertFalse(title.waitForExistence(timeout: 2))
    }

    func testFilterAndSelectionActions() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let title = app.textFields["inlineTaskTitle"]
        title.typeText("Find me")
        app.buttons["saveInlineTask"].tap()
        let filter = app.textFields["taskFilter"]
        filter.tap()
        filter.typeText("missing")
        XCTAssertTrue(app.staticTexts["No matching tasks"].waitForExistence(timeout: 5))
        app.buttons["Clear filter"].tap()
        let task = app.buttons["Find me"]
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.tap()
        XCTAssertTrue(app.buttons["editSelectedTask"].exists)
    }

    func testTaskDatesPersistAfterRelaunch() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let title = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        title.typeText("Dated task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Dated task")).firstMatch
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.tap()
        app.buttons["editSelectedTask"].tap()
        let start = app.switches["startDateToggle"]
        let due = app.switches["dueDateToggle"]
        XCTAssertTrue(start.waitForExistence(timeout: 5))
        XCTAssertEqual(start.value as? String, "0")
        XCTAssertEqual(due.value as? String, "0")
        start.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        XCTAssertEqual(start.value as? String, "1")
        due.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        XCTAssertEqual(start.value as? String, "1")
        XCTAssertEqual(due.value as? String, "1")
        app.buttons["saveTaskDetails"].tap()
        XCTAssertFalse(app.buttons["saveTaskDetails"].exists, app.debugDescription)

        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.tap()
        app.buttons["editSelectedTask"].tap()
        XCTAssertEqual(app.switches["startDateToggle"].value as? String, "1")
        XCTAssertEqual(app.switches["dueDateToggle"].value as? String, "1")
    }

    func testQuickCaptureCancelAndSave() {
        let app = freshApp()
        openSidebarSettingsMenu(app)
        app.buttons["Quick capture"].tap()
        let input = app.descendants(matching: .any)["captureInput"]
        XCTAssertTrue(input.waitForExistence(timeout: 5))
        input.tap()
        input.typeText("Call Alex @Office !star")
        app.buttons["captureParse"].tap()
        XCTAssertTrue(app.textFields["captureTitle"].waitForExistence(timeout: 5))
        app.buttons["Cancel"].tap()
        XCTAssertFalse(app.buttons["Call Alex"].exists)

        openSidebarSettingsMenu(app)
        app.buttons["Quick capture"].tap()
        let secondInput = app.descendants(matching: .any)["captureInput"]
        secondInput.tap()
        secondInput.typeText("Call Alex @Office !star")
        app.buttons["captureParse"].tap()
        app.buttons["captureSave"].tap()
        XCTAssertTrue(app.buttons["Call Alex"].waitForExistence(timeout: 5))

        openSidebarSettingsMenu(app)
        app.buttons["Quick capture"].tap()
        let directInput = app.descendants(matching: .any)["captureInput"]
        directInput.tap()
        directInput.typeText("Direct task without preview")
        app.buttons["captureSave"].tap()
        XCTAssertTrue(app.buttons["Direct task without preview"].waitForExistence(timeout: 5))

        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        XCTAssertTrue(app.buttons["Call Alex"].waitForExistence(timeout: 5))
    }

    func testHomeQuickActionsAtColdLaunch() {
        let actions: [(String, Bool?)] = [
            ("org.mlocraft.ios.add-to-inbox", false),
            ("org.mlocraft.ios.add-reminder", true),
            ("org.mlocraft.ios.open-inbox", nil),
        ]
        for (type, expectsReminder) in actions {
            let app = XCUIApplication()
            app.launchArguments = ["-ui-testing", "-ui-testing-reset", "-ui-testing-shortcut", type]
            app.launch()
            XCTAssertTrue(app.staticTexts["Inbox"].waitForExistence(timeout: 10), type)
            if let expectsReminder {
                XCTAssertTrue(app.descendants(matching: .any)["captureInput"].waitForExistence(timeout: 5), type)
                let input = app.descendants(matching: .any)["captureInput"]
                input.tap()
                input.typeText("Quick action task")
                app.buttons["captureParse"].tap()
                let toggle = app.switches["Remind me"]
                XCTAssertTrue(toggle.waitForExistence(timeout: 5), type)
                XCTAssertEqual(toggle.value as? String, expectsReminder ? "1" : "0", type)
                app.buttons["Cancel"].tap()
                XCTAssertFalse(app.buttons["Quick action task"].exists, type)
            } else {
                XCTAssertFalse(app.descendants(matching: .any)["captureInput"].exists, type)
            }
            app.terminate()
        }
    }

    func testSettingsWidgetsAndTouch3DNavigation() {
        let app = freshApp()
        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 10))
        openSidebarSettingsMenu(app)
        let settingsBtn = app.buttons["Settings"]
        XCTAssertTrue(settingsBtn.waitForExistence(timeout: 5))
        settingsBtn.tap()

        XCTAssertTrue(app.navigationBars["Settings"].waitForExistence(timeout: 5))

        // Open 3D Touch (IMG_0232.PNG)
        app.buttons["3D Touch"].tap()
        XCTAssertTrue(app.staticTexts["Add task to profile \"My Tasks\""].waitForExistence(timeout: 5))
        // The menu behind the sheet has buttons with the same titles.
        let touchBar = app.navigationBars["3D Touch"]
        XCTAssertTrue(touchBar.buttons["Edit"].exists)
        touchBar.buttons["Edit"].tap()
        XCTAssertTrue(touchBar.buttons["Done"].exists)
        touchBar.buttons.element(boundBy: 0).tap()

        // Open Widget (IMG_0233.PNG)
        app.buttons["Widget"].tap()
        XCTAssertTrue(app.staticTexts["Add to\nInbox"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.staticTexts["Add\nreminder"].exists)
        XCTAssertTrue(app.buttons["Update Widget Timelines Now"].exists)
        app.navigationBars.buttons.element(boundBy: 0).tap()

        // Done settings
        app.buttons["Done"].tap()
    }

    func testExpandedActionsAndSynchronizationSettings() {
        let app = freshApp()
        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 10))
        app.buttons["addTask"].tap()
        let title = app.textFields["inlineTaskTitle"]
        title.typeText("Action grid task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label CONTAINS %@", "task-", "Action grid task")).firstMatch
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText("Second grid task")
        app.buttons["saveInlineTask"].tap()
        let secondTask = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@ AND label CONTAINS %@", "task-", "Second grid task")).firstMatch
        XCTAssertTrue(secondTask.waitForExistence(timeout: 5))

        app.buttons["Expanded actions"].tap()
        let zoomIn = app.buttons["grid-Zoom In"]
        XCTAssertTrue(zoomIn.waitForExistence(timeout: 5))
        XCTAssertEqual(zoomIn.value as? String, "16")
        zoomIn.tap()
        XCTAssertEqual(zoomIn.value as? String, "18")
        app.buttons["grid-Zoom Out"].tap()
        XCTAssertEqual(zoomIn.value as? String, "16")

        app.buttons["grid-Context Filter"].tap()
        XCTAssertTrue(app.buttons["All Tasks"].waitForExistence(timeout: 5))
        app.buttons["All Tasks"].tap()
        app.buttons["grid-Flag Filter"].tap()
        XCTAssertTrue(app.buttons["All Tasks"].waitForExistence(timeout: 5))
        app.buttons["All Tasks"].tap()

        app.buttons["grid-Multiselect"].tap()
        XCTAssertTrue(app.buttons["multiselectDone"].exists)
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        secondTask.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        app.buttons["multiselectDelete"].tap()
        XCTAssertFalse(task.exists)
        XCTAssertFalse(secondTask.exists)
        app.buttons["multiselectDone"].tap()
        app.buttons["grid-Undo"].tap()
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        XCTAssertTrue(secondTask.waitForExistence(timeout: 5))
        app.buttons["grid-Redo"].tap()
        XCTAssertFalse(task.exists)
        XCTAssertFalse(secondTask.exists)

        openSidebarSettingsMenu(app)
        app.buttons["Settings"].tap()
        app.buttons["Synchronization"].tap()
        XCTAssertTrue(app.buttons["syncConnectButton"].waitForExistence(timeout: 5))
    }

    func testMultiselectShowsCompactSelectionScreenAndRestoresTaskList() {
        let app = freshApp()
        XCTAssertTrue(app.staticTexts["All Tasks"].waitForExistence(timeout: 10))
        for name in ["First selection task", "Second selection task"] {
            app.buttons["addTask"].tap()
            let input = app.textFields["inlineTaskTitle"]
            XCTAssertTrue(input.waitForExistence(timeout: 5))
            input.typeText(name)
            app.buttons["saveInlineTask"].tap()
        }

        app.buttons["Expanded actions"].tap()
        app.buttons["grid-Multiselect"].tap()
        XCTAssertTrue(app.staticTexts["0 Selected"].waitForExistence(timeout: 5))
        XCTAssertTrue(app.buttons["multiselectToggleAll"].exists)
        XCTAssertTrue(app.buttons["multiselectDone"].exists)
        XCTAssertFalse(app.buttons["openMenu"].exists)
        XCTAssertFalse(app.buttons["grid-Undo"].exists)
        XCTAssertEqual(app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@", "complete-")).count, 0)
        XCTAssertFalse(app.buttons["multiselectMove"].isEnabled)

        let first = app.buttons["First selection task"]
        XCTAssertTrue(first.waitForExistence(timeout: 5))
        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertEqual(first.value as? String, "Selected")
        XCTAssertTrue(app.staticTexts["1 Selected"].exists)
        XCTAssertTrue(app.buttons["multiselectMove"].isEnabled)
        XCTAssertTrue(app.buttons["multiselectCopy"].isEnabled)
        XCTAssertTrue(app.buttons["multiselectCut"].isEnabled)
        XCTAssertTrue(app.buttons["multiselectDelete"].isEnabled)

        app.buttons["multiselectToggleAll"].tap()
        XCTAssertEqual(first.value as? String, "Selected")
        XCTAssertEqual(app.buttons["multiselectToggleAll"].label, "None")
        app.buttons["multiselectDone"].tap()
        XCTAssertTrue(app.buttons["openMenu"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["multiselectMove"].exists)
        XCTAssertTrue(app.buttons["Expanded actions"].exists)
    }

    func testTaskRowStarPreviewAndTrashActions() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText("Row action task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons["Row action task"]
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        app.buttons["Star Row action task"].tap()
        XCTAssertTrue(app.buttons["Unstar Row action task"].exists)
        task.tap()
        app.buttons["More actions"].tap()
        app.buttons["Preview"].tap()
        XCTAssertTrue(app.navigationBars["Task Preview"].waitForExistence(timeout: 5))
        app.navigationBars.buttons.element(boundBy: 0).tap()
        app.buttons["More actions"].tap()
        app.buttons["Trash"].tap()
        XCTAssertFalse(task.exists)
        app.buttons["Expanded actions"].tap()
        let undoButton = app.buttons["grid-Undo"]
        XCTAssertTrue(undoButton.waitForExistence(timeout: 5))
        undoButton.tap()
        XCTAssertTrue(task.waitForExistence(timeout: 5))
    }

    func testSavedViewCreateAndEditButtons() {
        let app = freshApp()
        app.buttons["openMenu"].tap()
        let editViews = app.buttons["editSavedViewsButton"]
        XCTAssertTrue(editViews.waitForExistence(timeout: 5))
        editViews.tap()
        app.buttons["newSavedViewButton"].tap()
        let name = app.textFields["savedViewNameInput"]
        XCTAssertTrue(name.waitForExistence(timeout: 5))
        name.tap()
        name.typeText("Review View")
        app.buttons["saveSavedViewButton"].tap()
        XCTAssertTrue(app.staticTexts["Review View"].waitForExistence(timeout: 5))
        let reviewView = app.buttons.matching(NSPredicate(format: "identifier == %@ OR label BEGINSWITH %@", "savedViewRow-Review View", "Review View")).firstMatch
        XCTAssertTrue(reviewView.waitForExistence(timeout: 5))
        reviewView.tap()
        let onlyNext = app.switches["onlyNextActionsToggle"]
        XCTAssertTrue(onlyNext.waitForExistence(timeout: 5))
        if onlyNext.value as? String != "1" {
            onlyNext.coordinate(withNormalizedOffset: CGVector(dx: 0.9, dy: 0.5)).tap()
        }
        XCTAssertEqual(onlyNext.value as? String, "1")
        app.buttons["saveSavedViewButton"].tap()
        XCTAssertTrue(reviewView.waitForExistence(timeout: 5))
        reviewView.tap()
        let reloadedOnlyNext = app.switches["onlyNextActionsToggle"]
        XCTAssertTrue(reloadedOnlyNext.waitForExistence(timeout: 5))
        XCTAssertEqual(reloadedOnlyNext.value as? String, "1")
    }

    func testActionStripContextsAndMoveSheet() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        let title = app.textFields["inlineTaskTitle"]
        XCTAssertTrue(title.waitForExistence(timeout: 5))
        title.typeText("Context and Move Task")
        app.buttons["saveInlineTask"].tap()
        let task = app.buttons.matching(NSPredicate(format: "label BEGINSWITH %@", "Context and Move Task")).firstMatch
        XCTAssertTrue(task.waitForExistence(timeout: 5))
        task.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        XCTAssertTrue(app.buttons["actionStrip-contexts"].waitForExistence(timeout: 5))
        app.buttons["actionStrip-contexts"].tap()
        XCTAssertTrue(app.navigationBars["Contexts"].waitForExistence(timeout: 5))
        app.buttons["Cancel"].tap()
        XCTAssertFalse(app.navigationBars["Contexts"].exists)

        app.buttons["More actions"].tap()
        app.buttons["Move"].tap()
        XCTAssertTrue(app.navigationBars["Move"].waitForExistence(timeout: 5))
        app.buttons["Cancel"].tap()
        XCTAssertFalse(app.navigationBars["Move"].exists)
    }

    func testTaskLongPressActionsAndDoubleTapInlineTitle() {
        let app = freshApp()
        for name in ["First gesture task", "Second gesture task"] {
            app.buttons["addTask"].tap()
            let input = app.textFields["inlineTaskTitle"]
            XCTAssertTrue(input.waitForExistence(timeout: 5))
            input.typeText(name)
            app.buttons["saveInlineTask"].tap()
        }

        let first = app.buttons["First gesture task"]
        let second = app.buttons["Second gesture task"]
        XCTAssertTrue(first.waitForExistence(timeout: 5))
        XCTAssertTrue(second.waitForExistence(timeout: 5))

        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertTrue(app.buttons["editSelectedTask"].waitForExistence(timeout: 5))
        XCTAssertFalse(app.buttons["actionStrip-notes"].exists)
        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        XCTAssertTrue(app.buttons["actionStrip-notes"].waitForExistence(timeout: 5))
        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertFalse(app.buttons["actionStrip-notes"].exists)

        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        XCTAssertTrue(app.buttons["actionStrip-notes"].waitForExistence(timeout: 5))
        second.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).tap()
        XCTAssertFalse(app.buttons["actionStrip-notes"].exists)

        // Long pressing a different row selects it and opens only its action strip.
        first.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        second.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).press(forDuration: 0.7)
        XCTAssertEqual(app.buttons.matching(identifier: "actionStrip-notes").count, 1)

        second.coordinate(withNormalizedOffset: CGVector(dx: 0.5, dy: 0.5)).doubleTap()
        let inlineTitle = app.textFields["inlineEditTitle"]
        XCTAssertTrue(inlineTitle.waitForExistence(timeout: 5))
        XCTAssertEqual(inlineTitle.value as? String, "Second gesture task")
        XCTAssertFalse(app.buttons["actionStrip-notes"].exists)
        inlineTitle.typeText(" updated\n")
        XCTAssertTrue(app.buttons["Second gesture task updated"].waitForExistence(timeout: 5))
        app.terminate()
        app.launchArguments = ["-ui-testing"]
        app.launch()
        XCTAssertTrue(app.buttons["Second gesture task updated"].waitForExistence(timeout: 5))
    }

    func testRowFlagAndReorderControls() {
        let app = freshApp()
        app.buttons["addTask"].tap()
        app.textFields["inlineTaskTitle"].typeText("Flag and reorder task")
        app.buttons["saveInlineTask"].tap()

        let flag = app.buttons.matching(NSPredicate(format: "identifier BEGINSWITH %@", "rowFlag-")).firstMatch
        XCTAssertTrue(flag.waitForExistence(timeout: 5))
        XCTAssertEqual(flag.value as? String, "None")
        flag.tap()
        XCTAssertTrue(app.navigationBars["Flag"].waitForExistence(timeout: 5))
        app.buttons["Add default flags"].tap()
        app.buttons["Red Flag"].tap()
        XCTAssertEqual(flag.value as? String, "Red Flag")

        let reorder = app.buttons["Reorder tasks"]
        XCTAssertEqual(reorder.value as? String, "Off")
        reorder.tap()
        XCTAssertEqual(reorder.value as? String, "On")
        reorder.tap()
        XCTAssertEqual(reorder.value as? String, "Off")
    }
}
